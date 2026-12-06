---
type: Agent Instructions
title: AGENTS
---

## Introduction

- Terminal Control Center is a Windows tray app (Tauri 2: a React + TypeScript UI over a Rust core) that lists the scripts and tasks found under the folders it is given, says what each does from its own header, and runs them in terminals inside its own window.
- [PROJECT.md](./PROJECT.md) is the spec and the source of truth for behavior. [Implementation Plan](./DOCUMENTATION/Specs/Implementation Plan.md) says how v1 is built, milestone by milestone; read its Conventions and Shared Design before any work.
- The app's structure, tooling and look are copied from Tsundoku (`Apps\Tsundoku`). Copied files are this app's own: no link back, no shared package.

## Rules

1. `tcc-core` (`terminal-control-center/core`) has no Tauri dependency. Logic and its unit tests go there; `src-tauri` only exposes it as commands and events; the UI only presents.
2. Types the UI reads are Rust types in the core deriving `ts_rs::TS` with `#[ts(export)]`. `cargo test` writes them to `src/bindings`. Never hand-write a TypeScript type that mirrors a Rust one. Commit the regenerated files.
3. `src/api.ts` is the only file that calls `invoke`, `listen` or any Tauri API.
4. All UI text lives in `src/strings.ts`. Labels are Title Case, sentences are sentence case (workspace `DESIGN.md` → Copy). Text Windows draws (the tray's menu) lives in the Rust module that draws it.
5. Every color is a token from `src/index.css`. Never a raw color in a component.
6. Shortcuts with Ctrl and a letter are matched by `event.keyCode` (the Windows virtual key: A is 65, Z is 90), never by `event.key`. Fuzen's layout types BÉPO characters on AZERTY virtual keys.
7. Every automated test has a hard time limit and ends its whole process tree when it hits it. A test that starts a process uses a helper that fails after its limit instead of waiting.
8. Each script in `Scripts\` starts with `rem` lines saying what it does: the app itself reads them.
9. Variable and function names are descriptive and human-readable. Comments say what the surrounding code can't.
10. Never suppress, ignore or work around an ESLint, Clippy or TypeScript error or warning; fix the cause.
11. Every change bumps the patch version and gets an entry in [CHANGELOG](./CHANGELOG.md); a commit that bumps the version is tagged `vX.Y.Z`. A release bumps the minor version and folds in the patch entries since the previous one.
12. A change the checks can't confirm on their own gets a Koma check (`koma_create_check`: steps, what should happen, what Claude already tried), linked to its task, in the same commit.

## Layout


| Path                                | Contents                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `terminal-control-center/core`      | `tcc-core`: `settings` (`settings.json`: roots and Sources), `roots` (add, change, remove; the nesting check), `config/` (`.tcc.toml`: `model`, `edit` with `toml_edit`, `store`: reading, writing, moving, `ConfigError`), `database` (`tcc.db` and its migrations), `providers/` (one module per script type: `powershell`, `batch`, `vbscript`, `autohotkey`, `bash`, `python`, `npm`, `cargo`, `dotnet`; each says how its entries start, its default mode, and what it needs), `history` (the runs of entries, and `HistoryRecorder`), `launch` (`Launcher`: running an entry, its command line and details; `EntryError`), `describe` and `text` (header comments, encodings, first sentences), `index/` (`walk`, `cache`, `names`, `configure` (a config over the scan: overrides, `confirm` defaults, custom commands, orphans), `watch` (the `notify` watchers and their debouncer), and `Index` itself), `app_info` (what the UI reads at startup), `title_bar` (where the UI drew its maximize button, and the pointer's state on it), `windows_build` (Windows' build number, for xterm.js), `runner/` (runs in pseudo-consoles: `manager`, `session`, `job`, `environment`, `scrollback`, `arguments`; `interpreters` (finding a run's program on the fresh PATH, Git Bash), `detached` (Detached starts, and opening through a file association)), `sync` (poison-tolerant `lock`)                                                                                                |
| `terminal-control-center/src-tauri` | The Tauri app: `lib.rs` (plugins, the window, `app_info`, closing to the tray), `tray.rs` (the tray icon and its menu), `title_bar.rs` (the window over the UI's Maximize, for Snap Layouts), `runs.rs` (the run commands, `run-changed`, and the forwarder carrying output over a channel), `library.rs` (the root and index commands, `index-changed`, the startup scan), `entries.rs` (running an entry, its details and command line, Open in Editor, Reveal in Folder), `config.rs` (the config commands: settings, presets, commands, ignore globs, orphans, config location, `config_errors`), `shell.rs` (from Tsundoku's: the default folder app, and the `edit` verb or Notepad), `tauri.conf.json`, `tauri.dev.conf.json`, `capabilities/`, `icons/` (`source.svg` is the placeholder icon's source)                                                                                                                                                                                                                                                                                         |
| `terminal-control-center/src`       | The React UI: `App.tsx` (the window's layout), `main.tsx`, `api.ts`, `strings.ts`, `shortcuts.ts` (the window's keyboard handling and right-click menu), `errors.ts`, `undo.ts` (the toast's state), `motion.ts` (reduced motion, things opening and closing), `detailsDock.ts` (where the details panel goes), `terminals.ts` (the runs' xterm.js terminals, outside React), `terminalTheme.ts`, `useRuns.ts`, `useLibrary.ts` (roots and entries through TanStack Query, Add Folder…), `places.ts` (the sidebar's places and tree, `entryId`), `search.ts`, `sort.ts` (Recent, Most Used, Name; Recent's fifteen), `runStatus.ts` (a run's icon and label, for tabs, rows and details), `useNow.ts`, `providers.ts` (each type's icon and name), `panelLayout.ts`, `duration.ts`, `views/` (`EntriesView`, `SettingsView`), `components/` (the primitives copied from Tsundoku, plus `EntryRow`, `EntryDetails`, `EntrySettingsForm`, `LibrarySidebar`, `ConfirmButton`, `Modal`, `CommandDialog`, `RootConfigSettings`, `SourcesSettings`), `testEntries.ts` (an unconfigured entry's fields, for tests), `bindings/` (generated) |
| `Scripts`                           | `Dev.cmd`, `Check.cmd`, `Build.cmd`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `tests`                             | One-off and prototype scripts                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `DOCUMENTATION/Specs`               | The Implementation Plan                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |


## Building and Testing


| Script              | What it does                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Scripts\Dev.cmd`   | `tauri dev` with `tauri.dev.conf.json`: the identifier `io.github.fuzen777.terminal-control-center.dev` and the product name Terminal Control Center Dev, so a development build has its own single-instance lock, data folder and WebView data, and runs beside an installed copy. The UI reloads live; Rust changes rebuild and restart the app |
| `Scripts\Check.cmd` | `cargo fmt --check`, Clippy with warnings as errors, `cargo test` (which also regenerates `src/bindings`), then `tsc`, ESLint with no warnings allowed, and Vitest. Run it before every commit                                                                                                                                                    |
| `Scripts\Build.cmd` | The release build, `TerminalControlCenter.exe`, without an installer (`bundle.active` is `false`, and `--no-bundle`)                                                                                                                                                                                                                              |


- First setup: `npm install` in `terminal-control-center/`. Needs Rust (MSVC toolchain), Node and Visual Studio's C++ build tools.
- **This PC:** the git-ignored `.cargo/config.toml` at the project root sends Rust's build output to `D:\Dev\terminal-control-center\target`, since Google Drive would sync it and lock files mid-build. Without it, Cargo builds into `terminal-control-center/target`. The release exe lands in `<build folder>\release\TerminalControlCenter.exe`.
- `terminal-control-center/.cargo/config.toml` (committed) tells ts-rs to write to `src/bindings`.
- The version lives in `terminal-control-center/package.json`, which `tauri.conf.json` reads, and in `[workspace.package]` of `terminal-control-center/Cargo.toml`. Bump both together.
- `lib` is an rlib only: the `staticlib` and `cdylib` of Tauri's template are for iOS and Android.
- The UI alone runs in a browser with `npm run dev` in `terminal-control-center/` (port 1420): outside Tauri, `api.ts` returns stand-ins and actions do nothing.
- To drive the real app's UI from a script, start it with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223` set: its WebView then takes DevTools Protocol connections on that port (`http://127.0.0.1:9223/json` lists the page). Use Playwright from `python` (3.10), not `py`.
- Commit subjects follow `Title | description`. Commits use the GitHub noreply address in this repository's git config.

### Development and Release Builds

- The data folder is Tauri's `app_local_data_dir()`: `%LocalAppData%\io.github.fuzen777.terminal-control-center`, and the same with `.dev` for a development build. No portable mode, no environment variable.
- A development build never registers autostart.

## Technical Notes

- The main window starts hidden, transparent and frameless (`tauri.conf.json`). `lib.rs` applies Mica, which needs Windows 11, and records whether it worked. `main.tsx` reads that through `app_info` before the first render and sets `data-backdrop` on `<html>`: `mica` makes the page transparent, `solid` paints `--color-bg`. `App` shows the window after its first frame, and Rust shows it anyway after 3 seconds if the UI never does.
- `app_info` also gives Windows' build number (`windows_build.rs`, from `CurrentBuildNumber` in the registry, since `GetVersionEx` answers 6.2 to an app whose manifest names no later Windows). xterm.js needs it for `windowsPty` (M1).
- **Title bar**: `decorations: false`, so the UI draws the bar. Its top row carries `data-tauri-drag-region="deep"`: Tauri's drag script moves the window from any part of it that isn't a button, link or field, and a double-click there maximizes or restores. `WindowControls` are Minimize, Maximize or Restore Down and Close, 46 px wide and the bar's 56 px high, with Windows' own glyphs (`font-caption`).
- **Snap Layouts** need the window under the pointer to answer `WM_NCHITTEST` with `HTMAXBUTTON`, which the WebView never does. So `title_bar.rs` lays a child window of its own (`TCC_MAXIMIZE_BUTTON`) over the UI's Maximize, as Windows Terminal does; it draws nothing, handles its own clicks and sends `maximize-button` with a `MaximizeButtonState` for the button's look. Tsundoku's `AGENTS.md` → Technical Notes has the details and how it was checked.
- `single-instance` is the first plugin registered, as it requires: a second launch focuses the running window. `window-state` restores size, position and maximized state, never visibility.
- **Closing to the tray**: `on_window_event` prevents the main window's close request and hides it, as long as the tray icon was made (`tray::Tray`); without a tray icon, closing quits, since the window could never come back. The tray's left click and Show bring the window back (`focus_main_window`); Quit exits.
- Every Tauri permission the UI uses is listed in `src-tauri/capabilities/default.json`; `core:window:allow-show` is there for the hidden start.

### Runs

- `RunManager` (core) holds every run by `RunId` until it's closed. The app crate implements `RunListener` (emits `run-changed`) and `OutputSink` (one per attached terminal). `attach` hands the sink the scrollback and registers it under the run's output lock, so no byte is lost or doubled. The plan's table has no Rerun command: it's `restart_run`, which restarts a finished run under the same id, clears its scrollback and detaches its terminal; the UI then attaches again.
- `session.rs`: the waiter thread waits for the program, waits 150 ms, closes the pseudo-console (which ends the output pipe), joins the reader, then reports the end. A program that ends by itself has its job released (`ProcessTree::release` clears kill-on-close), so what it started in the background (an app a script opened) outlives its tab; after Stop, the job is ended.
- **ConPTY asks for the cursor position first.** portable-pty creates the pseudo-console with `PSEUDOCONSOLE_INHERIT_CURSOR`, so it writes `ESC[6n` and holds the program until it hears back. The session answers `ESC[1;1R` itself and strips the request from the output, so a run starts with no terminal attached and xterm.js never answers twice.
- Commands that take run ids are `async`, so a slow write never blocks the window's thread.
- `run_command_line` (development only) splits the text with `CommandLineToArgvW` and runs `cmd /d /c` with the parts, so quoted parts reach `cmd` whole.
- `terminals.ts` exposes the terminals as `window.tccTerminals` in development builds only, so a driving script can read a terminal's buffer.
- `.xterm .xterm-viewport` is made transparent in `index.css`: the WebGL renderer leaves xterm.css's black there.

### Roots and the Index

- `settings.json` and `tcc.db` are in the data folder, opened in `lib.rs`'s setup. `Library` (src-tauri) holds the `SettingsStore` and the `Index`; every enabled root is scanned at startup on a thread of its own.
- A scan walks the root once (`ignore`, parallel, no `.gitignore`), keeping the files an enabled provider claims by name; `IndexCache` reuses a file's cached entries while its size and modified time match. Development builds print `Scanned <root>: <files> files, <parsed> parsed…` to the console: a second start of an unchanged root parses nothing.
- Rows of the cache are keyed by root id, so removing and re-adding a folder (a new id) reads everything again.
- Root errors cross to the UI as a tagged `RootError` (`kind`); `errors.ts` words them from `strings.ts`.
- The roots query isn't refreshed by `index-changed`: a root added behind the UI's back (a script calling `add_root`) shows after a reload.

### Root Config

- `ConfigStore` (core) keeps each root's last good `RootConfig` and its `ConfigError`. `Library::refresh` reloads a root's config, then `Index::reconfigure` lays it over the last scan without walking; it answers false (and a scan follows) when the ignore globs or `[types]` changed, since those change what a scan finds. The index keeps each root's scan before its config (`Scanned`) for this.
- Every write goes through `ConfigStore::edit`: it reads the file again, refuses a file that doesn't parse (`ConfigWriteError::Broken`), makes the change on a `toml_edit` document (`config/edit.rs`), and writes atomically; a file left empty is deleted. A key equal to its default is removed (`confirm` against `Entry::confirm_by_default`, which isn't sent to the UI), then a table left empty.
- A new entry's settings go in a `[entries."path"]` table, so starring adds that header and `favorite = true`. A file holding only comments gets new top-level keys above them (`toml_edit` keeps a document's trailing comments last).
- Custom commands are entries of the Custom provider with `path` empty and the name as `task`; their settings live in `commands.<name>`. They run as `pwsh -NoProfile -Command <run>` in their folder (`launch::config_folder`). The UI tells them apart by `entry.command`.
- Run Mode is stored and shown, but every run still opens a tab until Detached (M5) and Elevated (M6) exist: the UI greys those two out.
- Working Folder for a batch file calls it by its whole path, which `cmd_unsafe_character` then checks.
- `watch.rs`: one recursive watcher per enabled root (`Library::watch`, dropped on disable and remove) plus one on `<data folder>\roots` for configs kept in the app, feeding one debouncer thread (500 ms of quiet). An event is kept only for the root's `.tcc.toml`, a file any provider claims (by name, whether or not its type is on), or a folder created, removed or renamed (a name without a dot). A watcher error counts as a config and file change.
- Orphans are settings whose key no scanned entry has, leaving out a file still on disk that the index skipped (type off, ignored). Relink candidates: the same file name elsewhere, or another file with the same extension in the same folder.
- `config-error` carries nothing: the UI reads `config_errors`. `index-changed` also invalidates the ignore globs and orphans queries, so a hand edit reaches Settings.

### Running Entries

- `run_entry` takes a `RunRequest` (the entry, the Arguments field's text or none, `another`, the tab's title, which the UI builds from `strings.ts`). `Launcher::run` returns the entry's run in progress instead of starting one unless `another`; none for the arguments means the entry's last arguments (`last_arguments`).
- `RunInfo` carries the entry it runs (none for a typed command line) and its arguments as typed. `HistoryRecorder` wraps the app's `RunListener`: each `Running` change of an entry's run inserts a `runs` row (so a Rerun is a new run) and each end updates it, before the UI hears of it. The UI then invalidates the entries and the details queries.
- `History::open` turns rows left `running` into `stopped`. `list_entries` joins each entry's latest run and run count (`History::annotate`, one grouped query).
- `runs.task` and `last_arguments.task` are `''` for an entry that isn't a task, so they can be keys. `started` is ISO 8601 with milliseconds, written by `history::iso_8601`.
- Open in Editor (`shell::edit_file`) reads the file type's `edit` verb through the shell's associations and runs it only when its program exists or it has a COM handler, else starts `System32\notepad.exe` with the path. It never uses `ShellExecute`'s default verb.

### Script Types and Detached Runs

- `Launcher::run` answers a `RunStart`: `tab` with the run, or `detached`. Before starting, it resolves the spec's program (and the provider's `needs`, npm's `npm`) with `interpreters::resolve` on the fresh environment's `Path`, so a missing one is `EntryError::MissingProgram` with the name as the run gave it; `strings.ts` (`installName`) says what to install. The resolved path replaces the program, since `std::process::Command` would search the app's own, stale PATH.
- `bash` never goes through `which`: it is Git Bash, from `InstallPath` under `HKLM\SOFTWARE\GitForWindows`, else `..\bin\bash.exe` from `git.exe`'s folder. `which` would find WSL's `System32\bash.exe` or the WindowsApps alias.
- Detached runs (`runner::detached::start`): `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP`, with `CREATE_BREAKAWAY_FROM_JOB` tried first, in no job of the app's, stdio null, the fresh environment. `History::detached` inserts the row with the mode and outcome `detached`, and no `run-changed` follows, so `useRuns` invalidates the entries and details itself.
- AutoHotkey (`Provider::opens_by_association`) always runs Detached through `ShellExecuteW` `open` on the file, whatever its mode says: the association runs AutoHotkey's launcher, which reads `#Requires`. No association is `MissingProgram { program: "AutoHotkey" }`.
- VBScript reads its mode from `RunOverrides::mode`: `wscript` Detached, `cscript //nologo` otherwise.
- Default modes: `Provider::default_mode` becomes `Entry::mode_by_default` (not sent to the UI); `edit::Defaults` carries it with `confirm`, so a mode equal to the type's default is removed from `.tcc.toml` and a `.vbs` set to Terminal writes `mode = "terminal"`.
- `Index::scan` drops redundant files after the cache (`without_redundant_files`): a batch file whose `FoundEntry::wraps` names a `.ps1` the scan has beside it, and a `Cargo.toml` under a folder whose manifest has `[workspace]` (`FoundEntry::workspace`). Both facts are cached with the file's entries; migration 3 cleared the cache so older rows are read again.
- `ParsedFile::absolute` lets Cargo look for `src/main.rs`; that file isn't watched by name, so a `main.rs` added later shows `run` once `Cargo.toml` changes or the root is rescanned.
- `set_source` saves the switch and rescans every enabled root in the background; `sources` lists them (`SourceSetting`). The counts in Settings → Sources come from the index, so a type that is off says Off.
- This app's own fixtures (`core/tests/fixtures/scripts`) are under the Coding root, so a development build lists them too.

### Known Limits

- **Batch names**: a batch file runs as `cmd /d /c call .\<name>` from its own folder, so no folder name can trip `cmd`. `portable-pty` quotes an argument only when it holds a space or a quote, and `cmd` splits an unquoted one at `&`, `(`, `)`, `,`, `;`, `=`; it expands `%` and `call` doubles `^` even inside quotes. So a file name (or an npm task name) holding `%` or `^`, or one of the others without a space, is refused with `EntryError::UnsafeName`.
- **Typed arguments** reach `cmd` the same way: an argument holding `&` without a space would start a second command. They are the user's own text, so they aren't checked.
- **Driving the UI**: in WebView2 at 150 %, a DevTools right-click delivers `contextmenu` to another element than its `mousedown`. Scripts open the row menu by dispatching `contextmenu` on the row; a real pointer is unaffected.

## Verified Behaviour

M1 spikes, 2026-11-25, in the development build driven over WebView2's DevTools port:


| Spike | Result                                                                                                                                                                                                                                                                                                                |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S1    | A raw channel message arrives as an `ArrayBuffer`                                                                                                                                                                                                                                                                     |
| S2    | `echo hi` shows `hi` and the tab ends Succeeded about 0.45 s after Enter                                                                                                                                                                                                                                              |
| S3    | Stop on `ping -t 127.0.0.1` and on `pwsh -NoProfile -Command "cmd /c ping -t 127.0.0.1"` leaves no `ping.exe`. Joining the job right after spawning (not suspended) held                                                                                                                                              |
| S4    | `pwsh -NoProfile` works: colors, history, Ctrl+C on `ping -t`, reflow on resize. `choice /c YN` takes a lowercase answer but ignores Shift+N: known limit, fix in TODO → Fixes → Terminal                                                                                                                             |
| S5    | `sudo` is stored at `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo`, `Enabled` (3 is Inline, as `sudo config` confirms). Inline `sudo cmd /c "whoami /groups \| findstr High"` asks through Windows' prompt and prints High Mandatory Level in the tab; Stop ends an elevated `ping -t` with no `ping.exe` left |


- The WebView doesn't fire `visibilitychange` when the window is hidden to the tray, so terminals stay attached while hidden; the output still arrives whole (20 of 20 `ping` replies, once each).

<!-- koma:start -->
## Issue Tracking (Koma)

- Run `koma prime` (or `koma ready --json`) to inspect unblocked work.
- Use the `koma` MCP server (`koma mcp`) for structured updates and comments.
- Log implementation notes with `koma_add_comment` (`author_type: "agent"`) instead of overwriting descriptions.
- Move verified work into `review` unless `AGENTS.md` asks to move directly to `done`.
- Change tasks, comments and checks only through Koma (MCP or CLI); never edit `.tasks/` files by hand, as that causes sync divergences.
<!-- koma:end -->
