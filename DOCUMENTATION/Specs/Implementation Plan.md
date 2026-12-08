---
type: Spec
---
# Terminal Control Center Implementation Plan

> [!abstract]
> How to build v1 of Terminal Control Center, in nine milestones, each small enough for one session and ending in a working, committed app. [PROJECT](../../PROJECT.md) says what the app does; this file says how and in what order. Written on 2026-11-25 for an agent that has not seen the design discussion.

## How to Use This Plan

1. Read, in this order: the workspace `AGENTS.md` and `DESIGN.md` (`C:\Users\Fuzen\Coding`), then [PROJECT](../../PROJECT.md), then this file's [Conventions](#conventions) and [Shared Design](#shared-design), then the milestone you are on.
2. Do one milestone at a time, in order. Never start one before the previous one's [Definition of Done](#definition-of-done) holds.
3. PROJECT.md is the source of truth for behavior. Where this plan and PROJECT.md disagree, stop and tell Fuzen.
4. Stop and ask Fuzen at every **Checkpoint**. They are decisions or actions that are his.
5. Tick the milestone's box in [Progress](#progress) when it is done, in the same commit.
6. Never guess an API. Read the crate's source under `%USERPROFILE%\.cargo\registry\src`, the package under `node_modules`, or Tsundoku's working code. Add dependencies with `cargo add` and `npm install`, which pick current versions; where Tsundoku already uses a dependency, use Tsundoku's version.
7. If the same problem resists two attempts, stop and report what was tried.

### Progress

- [x] M0 Scaffold and Shell
- [x] M1 Runner and Terminal
- [x] M2 Roots, Index and Entry List
- [x] M3 Running Entries and History
- [x] M4 Root Config
- [x] M5 Remaining Providers and Detached Runs
- [x] M6 Elevation and Registry Files
- [x] M7 Tray, Shortcut and Notifications
- [x] M8 Appearance, Keyboard and Release

### Definition of Done

Every milestone ends with all of these:

1. `Scripts\Check.cmd` passes.
2. Every line of the milestone's Acceptance list was checked in the running app (`Scripts\Dev.cmd`), not inferred from the code.
3. `FEATURES.md` describes what the user can now do; `AGENTS.md` describes what a future agent must know (new modules, commands, pitfalls found); `DESIGN.md` describes any new surface.
4. `CHANGELOG.md` has an entry and the version's patch number is bumped, in `terminal-control-center/package.json` and in `[workspace.package]` of `terminal-control-center/Cargo.toml` together.
5. One commit on `main`, pushed, then the tag `vX.Y.Z` pushed on its own.

---

## Reference: Tsundoku

Tsundoku (`C:\Users\Fuzen\Coding\Apps\Tsundoku`) is the same stack and the model for structure, tooling and look. Copy from it rather than writing afresh, then cut what this app doesn't need. Read its `AGENTS.md` once before M0.

| Need | Take it from |
| --- | --- |
| Repo files | `.gitignore`, `.gitattributes`, `.editorconfig`, `.markdownlint.json` |
| Cargo workspace, release profile | `tsundoku/Cargo.toml` |
| UI tooling | `tsundoku/package.json` (scripts and devDependencies), `vite.config.ts`, `tsconfig*.json`, `eslint.config.js`, `index.html` |
| Generated TypeScript types | `tsundoku/.cargo/config.toml` (`TS_RS_EXPORT_DIR`) and `ts-rs` in `core/Cargo.toml` |
| Window: hidden until painted, Mica, single instance, window state, plugin order | `src-tauri/src/lib.rs`: `run`, `focus_main_window`, `show_main_window_if_still_hidden` |
| Title bar drawn by the app, Snap Layouts on Maximize | `src-tauri/src/title_bar.rs`, `src/components/WindowControls.tsx` |
| Tray, start with Windows (`--in-tray`), global shortcut, notifications | `src-tauri/src/background.rs`: `start`, `show_tray`, `on_menu_item`, `quit`, `change_clipboard_shortcut`, `on_shortcut`, `announce`, `tell`, `window_in_front` |
| Theme, accent picker, Windows' color dialog | `src-tauri/src/appearance.rs`, `src/theme.ts`, `core/src/settings.rs` (`AppearanceSettings`, `Accent`, `Theme`), the Appearance part of `src/views/settings` |
| Settings file | `core/src/settings.rs` (`SettingsStore`), `core/src/atomic_file.rs` |
| SQLite with migrations | `core/src/database.rs` |
| Job Objects | `core/src/process.rs`: `create_job` and the `ProcessTree` around it |
| Opening a folder in the default folder app | `src-tauri/src/shell.rs`: `open_folder`, `in_background` |
| Tokens and primitives | `src/index.css`; `src/components`: `Button`, `IconButton`, `Card`, `Collapsible`, `ContextMenu`, `Menu`, `Popover`, `Tooltip`, `SegmentedControl`, `Field`, `EmptyState`, `StatusMessage`, `Section`, `Page`, `Sidebar`, `DetailsDock`, `ProgressBar`, `UndoToast`, `WindowControls`, `AppTitle`, `ViewTabs` |
| Text and shortcuts | `src/strings.ts` (the pattern), `src/shortcuts.ts` |
| Scripts | `Scripts\Dev.cmd`, `Check.cmd`, `Build.cmd` |

Copied files are this app's own from then on: no link back, no shared package.

---

## Conventions

### Layout

```text
Apps\Terminal Control Center\
  AGENTS.md  CHANGELOG.md  DESIGN.md  FEATURES.md  PROJECT.md  TODO.md
  DOCUMENTATION\Specs\Implementation Plan.md
  Scripts\              Dev.cmd  Check.cmd  Build.cmd  Install.cmd
  tests\                one-off and prototype scripts
  terminal-control-center\
    Cargo.toml  package.json  vite.config.ts  index.html  .cargo\config.toml
    core\               crate tcc-core: all logic, no Tauri dependency
    src-tauri\          crate terminal-control-center: window, plugins, commands
    src\                React UI (components\, views\, bindings\, strings.ts, api.ts)
```

### Names

| Thing | Value |
| --- | --- |
| Product name, window title | Terminal Control Center |
| Binary | `TerminalControlCenter` |
| Identifier | `io.github.fuzen777.terminal-control-center`; development: the same with `.dev` |
| Crates | `tcc-core` (`core`), `terminal-control-center` with lib `tcc_lib` (`src-tauri`) |
| Database | `tcc.db` |
| Root config | `.tcc.toml` |

### Rules

1. `tcc-core` has no Tauri dependency. Logic and its unit tests go there; `src-tauri` only exposes it as commands and events; the UI only presents.
2. Types the UI reads are Rust types in the core deriving `ts_rs::TS` with `#[ts(export)]`. `cargo test` writes them to `src/bindings`. Never hand-write a TypeScript type that mirrors a Rust one. Commit the regenerated files.
3. `src/api.ts` is the only file that calls `invoke`, `listen` or any Tauri API.
4. All UI text lives in `src/strings.ts`. Labels are Title Case, sentences are sentence case (workspace `DESIGN.md` → Copy).
5. Every color is a token from `src/index.css`. Never a raw color in a component.
6. Shortcuts with Ctrl and a letter are matched by `event.keyCode` (the Windows virtual key: A is 65, Z is 90), never by `event.key`. Fuzen's layout types BÉPO characters on AZERTY virtual keys.
7. Every automated test has a hard time limit and ends its whole process tree when it hits it. A test that starts a process uses a helper that fails after its limit instead of waiting.
8. Each script in `Scripts\` starts with `rem` lines saying what it does: the app itself reads them.
9. Variable and function names are descriptive and human-readable. Comments say what the surrounding code can't.

### Development and Release Builds

- `Scripts\Dev.cmd` runs `npm run tauri dev -- --config src-tauri/tauri.dev.conf.json`. That file overrides `identifier` and `productName` (Terminal Control Center Dev), so a development build has its own single-instance lock, data folder and WebView data.
- The data folder is Tauri's `app_local_data_dir()`. No portable mode, no environment variable.
- `bundle.active` is `false`: no installer. `Scripts\Build.cmd` runs `npm run tauri build -- --no-bundle`.
- A development build never registers autostart.

### Checking the UI

Tsundoku's `AGENTS.md` (Data and Testing) describes how a Tauri window is driven on this PC: WebView2's remote debugging port and Playwright from `python` (3.10), not `py`. Use the same way to check Acceptance lines. Fuzen's screen is 4K at 150%.

---

## Shared Design

Decisions already made, so milestones don't reopen them.

### Core Types

All in `tcc-core`, exported to TypeScript.

```rust
pub struct RootId(pub String);            // 8 random hex characters, stable for the root's life
pub enum ConfigLocation { InRoot, InApp }
pub struct Root { pub id: RootId, pub path: PathBuf, pub name: String, pub enabled: bool,
                  pub project_depth: u8, pub config_location: ConfigLocation }

pub enum ProviderId { PowerShell, Batch, Registry, VbScript, AutoHotkey, Bash, Python,
                      Npm, Cargo, DotNet, Custom }

/// An entry's identity. `path` is relative to the root, with forward slashes; `task` names a task
/// inside a manifest (an npm script) or a custom command. In `.tcc.toml` it is written `path#task`.
pub struct EntryKey { pub root: RootId, pub path: String, pub task: Option<String> }

pub enum RunMode { Terminal, Detached, Elevated }

pub struct Entry {
    pub key: EntryKey, pub provider: ProviderId,
    pub name: String,            // file stem, task name, or the config's override
    pub project: Vec<String>,    // the first `project_depth` folders
    pub subfolders: Vec<String>, // folders between the project and the file, see M2
    pub summary: String, pub description: String,
    pub mode: RunMode, pub confirm: bool, pub favorite: bool, pub hidden: bool,
    pub presets: Vec<ArgumentPreset>,
    pub last_run: Option<LastRun>, pub run_count: u32,
    pub registry_status: Option<RegistryStatus>,
}

/// What to start. Arguments are a list, never one glued string.
pub struct SpawnSpec { pub program: PathBuf, pub arguments: Vec<OsString>, pub folder: PathBuf }

pub trait Provider: Sync {
    fn id(&self) -> ProviderId;
    /// Whether this provider reads a file with this name. Looks at the name only, never the disk.
    fn claims(&self, file_name: &str) -> bool;
    /// The entries a file holds: one for a script, one per task for a manifest.
    fn parse(&self, file: &ParsedFile) -> Vec<FoundEntry>;
    fn default_mode(&self, entry: &FoundEntry) -> RunMode;
    fn spawn_spec(&self, entry: &Entry, file: &Path, arguments: &[String],
                  interpreter: Option<&str>) -> Result<SpawnSpec, RunError>;
}
```

### Commands and Events

Tauri commands, named as the UI calls them. Each milestone adds its own.

| Area | Commands | Events |
| --- | --- | --- |
| App | `app_info` | |
| Roots | `list_roots`, `add_root`, `update_root`, `remove_root`, `rescan` | |
| Index | `list_entries`, `orphaned_entries`, `relink_entry` | `index-changed` |
| Runs | `run_entry`, `attach_run`, `detach_run`, `write_run`, `resize_run`, `stop_run`, `close_run`, `list_runs` | `run-changed` |
| Config | `set_entry_setting`, `save_preset`, `remove_preset`, `save_command`, `remove_command`, `set_ignore_globs`, `set_type_override` | `config-error` |
| Entry actions | `open_in_editor`, `reveal_in_folder`, `command_line` | |
| Registry | `undo_registry_apply`, `registry_undo_conflicts` | |
| Settings | `sources`, `set_source`, `background_options`, `save_background_options`, `change_shortcut`, `appearance_options`, `save_appearance_options`, `pick_color` | |

### Database

`tcc.db`, with Tsundoku's migration pattern. One migration per milestone that needs one.

| Table | Columns |
| --- | --- |
| `index_cache` | `root_id`, `path`, `provider`, `size`, `modified`, `entries_json`; primary key (`root_id`, `path`, `provider`) |
| `runs` | `id`, `root_id`, `path`, `task`, `arguments`, `mode`, `started` (UTC, ISO 8601), `duration_ms`, `exit_code` (null while running, and for Detached), `outcome` (`running`, `succeeded`, `failed`, `stopped`, `cancelled`, `detached`) |
| `last_arguments` | `root_id`, `path`, `task`, `arguments` |
| `registry_snapshots` | `id`, `root_id`, `path`, `file_hash`, `taken`, `operations_json`, `undone` |

---

## M0 Scaffold and Shell

**Goal:** an empty app with the right skeleton: a Mica window with its own title bar that hides to the tray, checked and committed.

### Build

1. `git init` in `Apps\Terminal Control Center`, branch `main`. Copy the four repo files from Tsundoku and adapt `.gitignore` (`node_modules/`, `dist/`, `target/`, `terminal-control-center/src-tauri/gen/`, `.vscode/`, `*.log`, `/desktop.ini`, `/folder-icon.ico`).
2. Create `terminal-control-center/` from Tsundoku's files, not from `create-tauri-app`:
   - `Cargo.toml`: workspace of `core` and `src-tauri`, `version = "0.0.1"`, edition 2024, the release profile as is.
   - `package.json`: Tsundoku's scripts; dependencies `@tanstack/react-query`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, `lucide-react`, `react`, `react-dom`; devDependencies as Tsundoku's.
   - `core/Cargo.toml`: `serde`, `serde_json`, `thiserror`, `ts-rs`, `rusqlite` (bundled), `dirs`; `windows-sys` with only the features used (start with `Win32_Foundation`); dev-dependency `tempfile`.
   - `src-tauri/Cargo.toml`: `tauri` with `tray-icon`, `tauri-plugin-single-instance`, `tauri-plugin-window-state`, `tauri-plugin-opener`, `tauri-plugin-dialog`, `window-vibrancy`; `crate-type = ["rlib"]` and the `_lib` name as Tsundoku explains.
3. `src-tauri/tauri.conf.json`: Tsundoku's window block (`visible: false`, `transparent: true`, `decorations: false`), `width` 1200, `height` 760, `minWidth` 760, `minHeight` 480; `bundle.active: false`; CSP `default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src ipc: http://ipc.localhost`. No updater, no deep link. Add `tauri.dev.conf.json` with the `.dev` identifier and the Dev product name.
4. `src-tauri/capabilities/default.json`: Tsundoku's window permissions, `opener:default`, `dialog:allow-open`, `dialog:allow-ask`.
5. App icon: generate a placeholder with `npm run tauri icon` from a simple 1024 px PNG (a `>_` prompt in the signature blue on a dark rounded square). **Checkpoint:** tell Fuzen it is a placeholder.
6. `src-tauri/src/lib.rs`: single instance (a second launch focuses the window), window state (size, position, maximized), Mica with the `Backdrop` state, the hidden-until-painted pattern, `app_info` (version, `has_mica_backdrop`, Windows build number), `title_bar.rs` copied whole.
7. Tray, minimal: an icon with Show and Quit. The window's close request is prevented and hides the window instead. Quit exits.
8. UI: copy `index.css` and the primitives listed in [Reference: Tsundoku](#reference-tsundoku), each with what it imports. Remove what refers to Tsundoku's features. Set the accent tokens:

   | Token | Value |
   | --- | --- |
   | `--color-accent` | `light-dark(#1447e6, #51a2ff)` |
   | `--color-accent-hover` | `light-dark(#193cb8, #8ec5ff)` |
   | `--color-accent-fill` | `light-dark(#155dfc, #155dfc)` |
   | `--color-accent-fill-hover` | `light-dark(#1447e6, #2b7fff)` |

9. `App.tsx`: the title bar (app name, window controls), an empty sidebar and an empty content layer laid out as Tsundoku's, showing an empty state. `strings.ts`, `api.ts`, `main.tsx` (shows the window after the first paint).
10. `Scripts\Dev.cmd`, `Check.cmd` (Tsundoku's, without the prune step), `Build.cmd`, each with its `rem` header.
11. Docs: `AGENTS.md` (introduction, the [Rules](#rules) above, the layout, the commands, development against release builds), `DESIGN.md` (the declarations from PROJECT.md → Look, then the role-to-token mapping as Tsundoku's has it), `FEATURES.md` (title and an empty list), `CHANGELOG.md` (Tsundoku's header, entry `0.0.1`). Hand checks are Koma checks (`.tasks/checks/`), grown each milestone.

### Checkpoint

Before pushing: ask Fuzen to confirm creating the private GitHub repository `Fuzen777/Terminal-Control-Center` (`gh repo create … --private --source . --remote origin`). Creating it is his call. Until then, commit locally only.

### Acceptance

1. `Scripts\Dev.cmd` opens a window with Mica, the app's own title bar, working Minimize, Maximize (Snap Layouts appear on hover) and Close.
2. Close hides the window; the tray's Show brings it back; Quit exits.
3. A second launch focuses the first window.
4. The window's size and position survive a restart.
5. `Scripts\Check.cmd` passes; `Scripts\Build.cmd` produces `TerminalControlCenter.exe`.

---

## M1 Runner and Terminal

**Goal:** run any command line in a terminal tab inside the window, with input, colors, resize and Stop. This is the riskiest part, so it comes first, behind a development-only command field.

### Build: Core

Add `portable-pty` and the `windows-sys` features `Win32_System_JobObjects`, `Win32_System_Threading`, `Win32_System_Environment`, `Win32_Security`. Module `core/src/runner/`:

1. `environment.rs`: `fresh_environment() -> Vec<(OsString, OsString)>`. Open the process token (`OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY)`), call `CreateEnvironmentBlock(&mut block, token, 0)`, walk the block (UTF-16 `NAME=value` strings, each ending in a NUL, the block ending in an empty string), then `DestroyEnvironmentBlock`. On any failure return the process's own environment. This is what makes a PATH changed after sign-in visible without restarting the app.
2. `job.rs`: `ProcessTree` with `new()` (a Job Object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, from Tsundoku's `create_job`), `add(process_id)` (`OpenProcess` with `PROCESS_SET_QUOTA | PROCESS_TERMINATE`, then `AssignProcessToJobObject`) and `end()` (`TerminateJobObject`). Because each job closes with its handle, a crash of the app ends every run too.
3. `scrollback.rs`: a byte ring capped at 4 MiB that drops its oldest bytes.
4. `session.rs`: `RunSession`.
   - Start: `native_pty_system().openpty(size)`; a `CommandBuilder` from the `SpawnSpec` with `env_clear()` then the fresh environment and the folder; `pair.slave.spawn_command(...)`; drop the slave at once; `tree.add(child.process_id())` on the very next line; `master.take_writer()` once; `master.try_clone_reader()`.
   - Reader thread: read up to 8 KiB at a time, append to the scrollback, hand the bytes to the listener. A read of zero or a broken-pipe error is the end.
   - Waiter thread: `child.wait()`, record the exit code, wait 150 ms so the last output is read, then drop the master, which closes the pseudo-console and ends the reader. Only then report the run as ended.
   - `write(bytes)`, `resize(columns, rows)`, `stop()` (`tree.end()`; the outcome is `stopped` whatever the exit code).
5. `manager.rs`: `RunManager` holding the sessions by `RunId`: `start`, `stop`, `write`, `resize`, `attach`, `detach`, `close` (forget a finished run), `list`, `stop_all`. A `RunListener` trait (`output(run, bytes)`, `changed(run_info)`) is implemented in `src-tauri`, so the core stays free of Tauri.
6. `attach` must return the scrollback and register the live subscriber under one lock, so no byte is lost or sent twice between the two.

> [!warning]
>
> - A pseudo-console's output pipe does not end when the child exits. It ends when the pseudo-console is closed, which is why the waiter drops the master. Closing it too early cuts the last output; never closing it leaves the reader thread waiting forever.
> - The child joins its Job Object right after it starts rather than before. The gap is microseconds, against the tens of milliseconds an interpreter needs before it can start anything. If a test ever shows a child escaping, the fix is to create the pseudo-console and the process by hand with `CREATE_SUSPENDED`, as Tsundoku's `process.rs` does for plain processes. Note it in `AGENTS.md` if that happens.

### Build: Shell

`src-tauri/src/runs.rs`:

1. `attach_run(run, channel: Channel<InvokeResponseBody>)`: sends the scrollback as one `InvokeResponseBody::Raw`, then live output. The UI receives each message as an `ArrayBuffer`.
2. A forwarder per attached run gathers output and sends it at most every 16 ms or every 64 KiB, whichever comes first, so a build's flood of lines is a few messages a frame.
3. `write_run(run, text)`, `resize_run(run, columns, rows)`, `stop_run`, `close_run`, `list_runs`, and the `run-changed` event carrying `RunInfo` (id, title, state, start time, exit code).
4. Development only (`cfg!(debug_assertions)`): `run_command_line(text)`, which starts `cmd /d /c <text>` in the user's home folder.

### Build: UI

Add `@xterm/xterm`, `@xterm/addon-fit`, `@xterm/addon-webgl`, `@xterm/addon-search`.

1. `src/terminals.ts`: a registry of terminals outside React, keyed by run id. Each holds the `Terminal`, its `FitAddon`, and whether it is attached. `open(run, element)` moves the terminal's element into a tab's container; React never recreates a terminal on a re-render.
2. Options: `fontFamily` from `--font-mono`, `fontSize` 13, `scrollback` 10000, `windowsPty: { backend: "conpty", buildNumber }` with the build number from `app_info`, and a theme built from `src/terminalTheme.ts` (the sixteen ANSI colors, foreground, background, selection, cursor, for dark and for light; start from Windows Terminal's One Half Dark and One Half Light, with a transparent background so the content layer shows).
3. WebGL addon, disposed on `onContextLoss` so the terminal falls back to its default renderer.
4. A `ResizeObserver` on the container calls `fit()` and then `resize_run`, debounced by 50 ms.
5. `term.onData(text => write_run(run, text))`.
6. `attachCustomKeyEventHandler`, by `event.keyCode` with Ctrl alone: 67 (C) with a selection copies it and returns `false`, without a selection it passes through and interrupts; 86 (V) reads the clipboard, calls `term.paste(text)` and returns `false`.
7. Attaching always means `term.reset()`, then writing the scrollback, then live output. On `visibilitychange` to hidden, detach every terminal; on visible, attach again. The core keeps buffering in between.
8. `TerminalPanel` at the bottom of the content layer: a tab per run (title, a spinner or a success or failure icon, the duration in tabular figures, Stop, Rerun, Close), a drag handle to resize, Collapse and Maximize. Its height and state persist in `localStorage`.
9. A development-only command field above the panel (`import.meta.env.DEV`) calling `run_command_line`.

### Spikes

Run each, and write the result under a "Verified Behaviour" heading in `AGENTS.md`.

| Spike | Check | If it fails |
| --- | --- | --- |
| S1 | A raw channel message arrives as an `ArrayBuffer` | Send base64 text and decode it in `api.ts` |
| S2 | `echo hi` shows `hi`, and the tab ends with exit code 0 within a second | Adjust the waiter's order and delay |
| S3 | Stop on `ping -t 127.0.0.1`, and on `pwsh -NoProfile -Command "cmd /c ping -t 127.0.0.1"`, leaves no `ping.exe` (`Get-Process ping`) | Create the process suspended (see the warning above) |
| S4 | `pwsh -NoProfile` is usable: colors, arrow keys, history, Ctrl+C on a `ping -t`; `choice /c YN` takes its answer; resizing the panel reflows | Fix before going on |
| S5 | With `sudo` in inline mode, `sudo cmd /c "whoami /groups \| findstr High"` asks through Windows' prompt and prints in the tab; Stop ends an elevated `ping -t` | Elevated runs in M6 use the external window only; tell Fuzen |

> [!info]
> On 2026-11-25 this PC had `C:\Windows\System32\sudo.exe` but no `Enabled` value under `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo`, so `sudo` was off. Microsoft documents the modes as 0 disabled, 1 new window, 2 input closed, 3 inline. S5 also confirms that this key is where the mode is stored: read it before and after the setting changes.

### Checkpoint

S5 needs Fuzen to turn on Settings → System → For developers → Enable sudo, in Inline mode. Ask him, then run S5. Report S5's result to him either way.

### Tests

Core, each with a 10-second limit: `cmd /c echo hello` gives `hello` and exit code 0; `cmd /c exit 3` gives 3; `ping -n 30 127.0.0.1` stopped after a second ends within two and leaves no child; the scrollback keeps its cap; the fresh environment has `Path` and `SystemRoot`.

### Acceptance

1. Typing `pwsh -NoProfile` in the development field opens a tab with a working prompt.
2. Two runs at once each keep their own tab, output and state.
3. Hiding the window during `ping -n 20 127.0.0.1` and showing it again shows every line, in order, once.
4. Stop ends a run at once; Rerun starts it again in the same tab; Close removes a finished tab.
5. Quitting with a run in progress leaves no process behind.

---

## M2 Roots, Index and Entry List

**Goal:** add a folder and see its PowerShell, batch and npm entries, with descriptions, searchable and sorted by name. Nothing runs from the list yet.

### Build: Core

Add `ignore`, `globset`, `encoding_rs`.

1. `settings.rs`: `SettingsStore` over `settings.json`, from Tsundoku's. `Settings { roots, sources, background, appearance }`. `sources` maps each `ProviderId` to on or off; the defaults are PowerShell, Batch, Registry, VBScript, AutoHotkey, npm and Custom on, and Bash, Python, Cargo and .NET off.
2. `roots.rs`: add, update, remove. A root's path must exist and be a folder, and must not be inside another root or contain one (compare canonical paths without regard to case). A new root gets `project_depth` 2 and the folder's name.
3. `text.rs`: `decode(bytes) -> String`: UTF-8 with or without a byte-order mark, UTF-16 with one, else Windows-1252. `first_sentence(text)`: up to the first `.`, `:` at a line's end, or line break.
4. `describe.rs`: `leading_comment(lines, prefixes, skipped)`: the first run of consecutive lines that start with one of the prefixes, after skipping blank lines and lines the `skipped` test accepts; prefixes are stripped and the lines joined with spaces, a blank comment line making a paragraph break.
5. `providers/powershell.rs`: claims `*.ps1`. Description: in the first `<# … #>` block, the text under `.SYNOPSIS` up to the next `.KEYWORD` line, then the text under `.DESCRIPTION` as the rest. A block comment with no keyword is the description as is (Tsundoku's `Capture-Fixtures.ps1` does this). Without a block comment, the leading `#` lines, skipping `#Requires` and `#!` lines.
6. `providers/batch.rs`: claims `*.cmd` and `*.bat`. Description: the leading `rem`, `REM`, `@rem` or `::` lines, skipping `@echo off`, `setlocal …`, `title …` and `chcp …`.
7. `providers/npm.rs`: claims `package.json`. One entry per key of `scripts`. A script named `pre<x>` or `post<x>` where `<x>` is another script is left out. The description comes from a built-in table (dev, start, build, preview, test, lint, format, check, tauri, clean, typecheck, and `test:<x>`, `build:<x>`, `lint:<x>` as variants); without a match, the command line is the summary.
8. `index/walk.rs`: `ignore::WalkBuilder` with `standard_filters(false)`, `hidden(false)`, `follow_links(false)`, `build_parallel()`, and `filter_entry` refusing the folder names in PROJECT.md → Assumptions → Index and anything matching the root's ignore globs. A file is kept when an enabled provider claims its name; its size and modified time are read then.
9. `index/cache.rs`: for each kept file, reuse the cached entries when size and modified time match, else read, parse and store. Rows for files that are gone are deleted.
10. `index/names.rs`: from a relative path, `project` is its first `project_depth` folders (fewer when the file is shallower) and `subfolders` the folders between the project and the file, minus a last folder named `Scripts` in any case and minus a folder whose name equals the project's last folder once both are lower-cased with spaces as hyphens (`Apps/Kotodama/kotodama/scripts/release.ps1` shows as Apps › Kotodama › release). `Game Mods/Enshrouded/My Mods/Grimoire/Scripts/Build.ps1` shows as Game Mods › Enshrouded › My Mods › Grimoire › Build.
11. `index/mod.rs`: `Index` holds the entries of every root; `rescan(root)` replaces that root's; a listener reports the change.

### Build: Shell and UI

1. Commands for roots, `list_entries`, `rescan`; the `index-changed` event. Every enabled root is scanned at startup, off the window's thread.
2. `add_root` opens the folder dialog from the UI (`@tauri-apps/plugin-dialog`), then passes the path.
3. Layout: the sidebar with Favorites, Running and Recent (empty for now) and the tree of roots, categories and projects; the entry list with a search field, type filter toggles, and a Name sort; the terminal panel below.
4. `EntryRow`: the type's lucide icon, the name line (project and subfolders in Text Secondary, the name in Text Primary), the summary on one line with the full description as its `title`, both truncated with an ellipsis.
5. `src/search.ts`, a pure function with tests: the query splits on spaces; every word must be found, without regard to case, in the name, the project and subfolders, the description or the path. Results rank by where the first word matched: name start, name, project, description, path; then by the current sort.
6. Settings view → Roots: Add Folder…, and per root its name, Enabled, Project Depth (0 to 4), Remove (inline confirm).
7. Empty states: no root yet (Add Folder…), a root with no entry, a search with no result.

### Tests

Fixtures in `core/tests/fixtures/scripts`, copied shapes of real files: a `.SYNOPSIS` script, a keyword-less block comment, leading `#` lines after `#Requires`, a `rem` batch with `title`, a `::` batch, a `package.json` with `predev` and `dev`. Walk tests on a temporary tree: an excluded folder is never entered, a disabled provider's files are never read (assert on a counter), a changed file is re-parsed and an unchanged one is not, a removed file leaves the cache. `names.rs` and `search.ts` tests for the examples above.

### Acceptance

1. Adding `C:\Users\Fuzen\Coding` lists entries within a second, and nothing from `Quartz\.vscode-test` or any `node_modules`.
2. The many `Build.ps1` files each read differently, by their mod's folder.
3. `Apps › Tsundoku › Check` shows the first sentence of its `rem` header.
4. Searching `tsun check` finds it; clearing the search restores the list.
5. A second start lists the entries without re-reading unchanged files (log the parse count in development).
6. A root nested in another is refused with a message.

---

## M3 Running Entries and History

**Goal:** run an entry from the list into a tab, and have Recent, Most Used, Running and the last-run status work.

### Build

1. `spawn_spec` for the three providers:
   - PowerShell: `pwsh -NoProfile -ExecutionPolicy Bypass -File <file> <arguments…>`.
   - Batch: `cmd /d /c call <file> <arguments…>`, in the file's folder.
   - npm: `cmd /d /c npm run <task>`, in the manifest's folder; extra arguments follow a `--`.
2. `runner/arguments.rs`: the Arguments field's text becomes a list with Windows' own rules (`CommandLineToArgvW`).
3. A guard for `cmd`: `portable-pty` quotes an argument only when it holds a space or a quote, and `cmd` then splits an unquoted one at `&`, `(`, `)`, `,`, `;` or `=`; it expands `%` and `call` doubles `^` even inside quotes. Decided with Fuzen on 2026-11-25: a batch file runs as `call .\<name>` from its own folder, so no folder name matters, and only a file name holding `%` or `^`, or one of the others without a space, is refused with a message naming the character. List this under Known Limits in `AGENTS.md`.
4. `run_entry(key, arguments, another)`: resolves the entry, builds the spec, starts the run, inserts its `runs` row, and stores the arguments in `last_arguments`. If the entry is already running and `another` is false, it returns the running run's id and the UI shows that tab. The row is updated when the run ends: duration, exit code, and the outcome (`succeeded` for 0, `failed` otherwise, `stopped` after Stop).
5. `history.rs`: per entry, the last run and the run count, joined into `Entry`. Runs still marked `running` at startup become `stopped`.
6. UI:
   - The row gains its last run (an icon and "3 min ago", with success always an icon, never color alone) and a Run icon button; Enter runs the selected row; the arrow keys move the selection from the search field.
   - Sort by Recent, Most Used or Name (a segmented control). The sidebar's Running lists runs in progress, Recent the last fifteen distinct entries.
   - Tabs are titled with the entry's name line. A running entry's Run button shows its tab.
   - The details dock (Tsundoku's `DetailsDock`): full description, the path and `command_line(key, arguments)` in monospace and selectable, the Arguments field (starting from the last arguments), the last five runs.
   - The row's context menu: Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path.
7. `open_in_editor`: `ShellExecuteW` with the verb `edit`; if the file type has none, start `notepad.exe` with the path. Never the verb `open`.
8. `reveal_in_folder`: Tsundoku's `shell.rs`, which opens the default folder app (Directory Opus on this PC) without its dialogs.

> [!danger]
> Opening a `.cmd`, `.ps1`, `.vbs` or `.reg` with its default action runs or imports it. Open in Editor must only ever use the `edit` verb or an editor started with the path.

### Tests

`spawn_spec` for each provider, including a path with spaces and curly quotes; the `cmd` guard; argument splitting (`-Tag "v1 final" -DryRun`); a temporary batch file in a folder named `a & b (c)` runs and prints its own folder; history counts and the `running` to `stopped` repair.

### Acceptance

1. Enter on `Apps › Tsundoku › Check` runs it in a tab titled with that name, and the row then shows its outcome and time.
2. Running it again while it runs shows the same tab; Run Another opens a second.
3. `Apps › Poids Vesta Venus › Deploy` asks its question in the tab and takes the answer.
4. An npm `dev` entry runs until Stop, and Stop leaves no `node.exe` from it.
5. Recent and Most Used reorder the list correctly after a few runs, and survive a restart.
6. Open in Editor opens the script in an editor and runs nothing.

---

## M4 Root Config

**Goal:** `.tcc.toml` works in both directions: the app reads and writes it, hand edits apply live, and favorites, hiding, presets, confirmations and custom commands all exist.

### Build: Core

Add `toml_edit`, `toml`, `notify`, `regex`.

1. `config/model.rs`: `RootConfig { ignore, types, entries, commands }` as PROJECT.md → Data and State → Root Config describes, read with `serde`.
2. `config/store.rs`:
   - The file is `<root>\.tcc.toml`, or `<data folder>\roots\<root id>.toml` for `ConfigLocation::InApp`. A missing file is an empty config. Changing a root's location moves the file; if both exist, ask which to keep.
   - A file that fails to parse is never overwritten: keep the last good config in memory, emit `config-error` with the line and message, and refuse writes until it parses again.
   - Every write: read the file again, parse it into a `toml_edit::DocumentMut`, change only the key at hand, remove a key set back to its default and a table left empty, write atomically. Comments and order are kept.
3. Overrides apply when the index assembles its entries: `name`, `description`, `favorite`, `hidden`, `folder`, `mode`, `interpreter`, `confirm`, `presets`.
4. `confirm` defaults to true for the Registry provider and for a name or file stem matching `(?i)deploy|publish|release|delete|remove|uninstall`. An explicit `confirm = false` wins.
5. `ignore` globs join the walk's filter. A `types` override wins over the Sources setting for that root.
6. Custom commands are entries of the Custom provider with an empty `path` and the command's name as `task`. Their project comes from `folder`. They run as `pwsh -NoProfile -Command <run>` in `folder` (relative to the root, or absolute).
7. Orphans: config entries whose file or task the index doesn't have. `orphaned_entries` lists them with candidates (indexed entries with the same file name); `relink_entry` renames the key.
8. `index/watch.rs`: one recursive `notify` watcher per enabled root. Drop an event at once when its path has an excluded folder name; keep it when it is the root's `.tcc.toml` or a file an enabled provider claims; then debounce 500 ms and rescan that root. The cache keeps a rescan cheap.

### Build: UI

1. The row's favorite star, in the signature color when on; the sidebar's Favorites.
2. The details dock's settings, each saved the moment it changes: Display Name, Description, Hidden, Working Folder, Run Mode (a segmented control), Interpreter (only for PowerShell and Python), Confirm Before Running.
3. Presets beside the Arguments field: a menu of presets that fills the field, Save as Preset…, and Remove on each.
4. Confirm Before Running: the row's Run turns into a `danger` Confirm that reverts on a click elsewhere; Enter needs a second Enter within the same selection.
5. Show Hidden in the list's toolbar; hidden rows are dimmed and can be restored.
6. New Command…, on a root or project in the sidebar's context menu: a modal with Name, Command, Folder and Description. Edit and Remove on a custom command's row.
7. Settings → Roots, per root: Ignore Globs (one per line), Keep Config in the App, and the orphaned entries with Relink (a menu of candidates) and Remove.
8. A `config-error` shows as a status message at the top of the list, with the file's path and the parser's message.

### Tests

A write keeps comments and key order; a default removes its key and then its empty table; a broken file is never overwritten; the `confirm` defaults; an ignore glob removes entries; orphan detection and relinking; a watcher event under `target\` causes no rescan; a hand edit of `.tcc.toml` reaches the index.

### Acceptance

1. Starring an entry adds exactly one line to `C:\Users\Fuzen\Coding\.tcc.toml`, and `git diff` shows only that.
2. Editing the file by hand (a new `name`) changes the row within a second, with the app open.
3. A comment written in the file survives the app's next write.
4. `Deploy`, `publish` and `release` entries ask for confirmation; one with `confirm = false` doesn't.
5. A custom command Pull Workspace (`git pull` in `.`) runs in a tab.
6. Renaming a script that has settings lists it as orphaned, and Relink restores its settings.
7. Creating a new `.cmd` in a project makes it appear without a restart.

---

## M5 Remaining Providers and Detached Runs

**Goal:** every type except registry files, each switchable, and runs with no console.

### Build

Add `which`.

1. `runner/interpreters.rs`: finds a program on the fresh PATH with `which`. Git Bash is `InstallPath` under `HKLM\SOFTWARE\GitForWindows` plus `bin\bash.exe`, else `bash.exe` beside `git.exe`'s parent; never `C:\Windows\System32\bash.exe`, which is WSL. A missing interpreter fails the run with a message naming what to install.
2. Providers:

   | Provider | Claims | Entries and description | Runs as |
   | --- | --- | --- | --- |
   | VBScript | `*.vbs` | Leading `'` lines | Detached: `wscript.exe <file>`; Terminal: `cscript.exe //nologo <file>` |
   | AutoHotkey | `*.ahk` | Leading `;` lines, skipping `#Requires` and `#SingleInstance` | Detached: `ShellExecuteW` with the verb `open`, so the file association picks the right AutoHotkey version |
   | Bash | `*.sh` | `#` lines after the shebang | Git Bash's `bash <file>` |
   | Python | `*.py` | The module docstring, else leading `#` lines. Listed only when the file has a `if __name__ == "__main__":` line, or sits in a folder named `scripts` or `tools`; never `test_*.py`, `*_test.py` or `conftest.py` | `py <file>`; `python` when the entry's interpreter says so |
   | Cargo | `Cargo.toml` | `build`, `check`, `test`, `clippy`, `fmt`, and `run` when it has a `[[bin]]` or `src/main.rs`. Skipped when a folder above it, inside the root, holds a `Cargo.toml` with `[workspace]` | `cargo <task>` in its folder |
   | .NET | `*.sln`, `*.slnx`, `*.csproj` | A solution gives `build` and `test`; a project whose `OutputType` is `Exe` or `WinExe` gives `run` | `dotnet <task> <file>` |

3. Detached runs: started with `std::process::Command` and `CREATE_NO_WINDOW`, in no Job Object, so they outlive the app. They open no tab; a toast says "Started <name>"; the `runs` row has the outcome `detached`.
4. Wrapper folding, in the batch provider: after removing `@echo off`, comments, `title`, `setlocal`, `endlocal`, `pause`, `exit` lines and blank lines, a file with exactly one line that starts `pwsh` or `powershell`, ends in `-File "%~dp0<name>.ps1"` with an optional `%*`, and names a `.ps1` beside it, is left out of the index when that `.ps1` is indexed. A wrapper passing anything else stays.
5. Settings → Sources: a row per type with its switch and how many entries it has. Switching one on rescans; a type that is off is not walked for, read or parsed.
6. The type filter toggles in the list show only enabled types that have entries.

### Tests

A description fixture per provider; the Python listing rule; the Cargo workspace rule; the folding rule against `Restart Explorer.bat` (folds), `start-app-visible.cmd` (stays, it passes `-Visible`) and a wrapper whose `.ps1` is missing (stays); the Git Bash lookup with a faked registry and PATH.

### Acceptance

1. With every source on, `Coding` lists entries of each type; with Python off, no `.py` file is read (the development parse count shows it).
2. `PowerShell › Restart Explorer` appears once, described by its `.ps1`.
3. `Apps › Kotodama › start-tray` (a `.vbs`) starts with a toast and no tab.
4. An `.ahk` entry reloads its script.
5. `cargo check` on Tsundoku's workspace runs in a tab; the vendored crates under `Game Mods` give no entry of their own beyond their top workspace.
6. Renaming Git Bash's folder away (or faking its absence) fails a `.sh` run with a message, not a crash.

---

## M6 Elevation and Registry Files

**Goal:** Elevated runs, and registry files with their status, snapshot and Undo.

### Build: Elevation

Add the `windows-sys` features `Win32_UI_Shell` and `Win32_System_Registry`.

1. `runner/elevation.rs`: `sudo_mode()` gives Unavailable (no `sudo.exe`), Disabled, NewWindow, InputClosed or Inline, from the place S5 confirmed.
2. Inline: the spawn spec is wrapped, `sudo.exe` as the program and the original program and arguments after it, and runs as a normal terminal run.
3. Otherwise, the external window: `ShellExecuteExW` with the verb `runas` and `SEE_MASK_NOCLOSEPROCESS`, running `cmd.exe` with parameters built by hand as `/d /s /c ""<program>" <arguments> & pause"`. A thread waits on the process handle and records the exit code. A toast says the output isn't captured and that enabling `sudo` in Inline mode keeps it in the app. Windows' prompt declined (error 1223) is the outcome `cancelled` and shows nothing.
4. An entry is Elevated when its mode says so: by default only registry files that touch a hive other than `HKEY_CURRENT_USER`.

### Build: Registry

Add `winreg`, `sha2`.

1. `registry/parse.rs`: decode with `text::decode`; the first line is `Windows Registry Editor Version 5.00` or `REGEDIT4`; a line ending in `\` continues on the next; `;` starts a comment outside a string. Gives a list of operations:

   | Line | Operation |
   | --- | --- |
   | `[HIVE\Key]` | The key exists |
   | `[-HIVE\Key]` | The key is deleted, with everything under it |
   | `"Name"="text"`, `@="text"` | A string value; `\\` and `\"` are escapes; `@` is the default value |
   | `"Name"=dword:0000002a` | A 32-bit number |
   | `"Name"=hex:…`, `hex(2):…`, `hex(7):…`, `hex(b):…`, `hex(N):…` | Binary, expandable string, multi-string, 64-bit number, or type N. In `REGEDIT4` files string data is ANSI, in version 5 UTF-16 |
   | `"Name"=-` | The value is deleted |

   Hive names: `HKEY_LOCAL_MACHINE`, `HKEY_CURRENT_USER`, `HKEY_CLASSES_ROOT`, `HKEY_USERS`, `HKEY_CURRENT_CONFIG`.
2. `registry/view.rs`: a `RegistryView` trait (`value(key, name)`, `key_exists(key)`, `subtree(key)`), implemented over `winreg` and by an in-memory fake for tests. `HKEY_CLASSES_ROOT` is read through `HKEY_CLASSES_ROOT` itself, the merged view an import writes through.
3. `registry/status.rs`: an operation is applied when the registry already shows its result (a value with the same type and the same data, ignoring trailing NULs of strings; an absent value or key for a deletion). All applied is Applied, none is Not Applied, otherwise Partly. A file with no operation (a template that is all comments) has no status and can't be applied: its row says so.
4. The registry provider: claims `*.reg`; description from the leading `;` lines, else a generated sentence naming the first key and the number of values; mode Elevated or Terminal as above; runs as `reg import <file>`.
5. `registry/snapshot.rs`: before an import, for each operation, record what is there: whether the value or key exists, a value's type and data, a deleted key's whole subtree. Stored in `registry_snapshots` with the file's SHA-256.
6. The apply flow in `run_entry`: take the snapshot, run the import, and when it ends recompute the status. On success, a toast "Applied <name>" with Undo, kept ten seconds.
7. `registry/undo.rs`: writes an inverse file to `<data folder>\undo\<snapshot id>.reg` (version 5, UTF-16 with a byte-order mark, CRLF): a value that existed gets its old data back, a value that didn't is deleted, a deleted value or key is restored, and a key the import created is deleted only if it now holds nothing but what the import put there. It runs through the same import path, elevated when needed, then marks the snapshot undone.
8. Before an undo, `registry_undo_conflicts` compares the registry with what the import wrote. Any difference is listed in a dialog (key, value, current data) with Undo Anyway (`danger`) and Cancel.
9. UI: the status as a badge on the row and in the details; the action is labeled Apply; Undo Last Apply in the details while a snapshot that isn't undone exists.

> [!danger]
> Tests and checks never import into `HKLM` or `HKCR`, and never touch Fuzen's real `.reg` files' keys. Live tests use only `HKCU\Software\TerminalControlCenterTest`, and delete it when they end, pass or fail.

### Tests

Parser fixtures in both encodings covering each line kind and a continued `hex` line; status, snapshot and undo generation against the fake view, including a created key that gained other values (not deleted) and a deleted subtree (restored whole); one live round trip under the test key: apply, check Applied, undo, check the key is as before.

### Acceptance

1. `Registry › AAC Enable` and `AAC Disable` show opposite statuses, read without elevation.
2. Applying a test file that writes under `HKCU\Software\TerminalControlCenterTest` needs no elevation, shows Applied, and Undo returns the key to its earlier state, value for value.
3. Applying a file that touches `HKLM` goes through `sudo` in its tab when `sudo` is Inline, or opens the external window with the toast when it isn't. Use a file Fuzen names for this check. **Checkpoint:** ask him which.
4. Changing a value by hand after an apply makes Undo list it as a conflict.
5. `“New File” Collection.reg`, which is all comments, shows that it has nothing to apply.

---

## M7 Tray, Shortcut and Notifications

**Goal:** the app lives in the background as PROJECT.md → Showing the Window describes.

### Build

Add `tauri-plugin-global-shortcut`, `tauri-plugin-autostart`, `tauri-plugin-notification`, wired as in Tsundoku's `run`.

1. `BackgroundSettings { shortcut: Option<String>, start_with_windows: bool }`.
2. The shortcut is captured in the UI: a field that, while focused, reads the next key press. Build the accelerator from the modifiers and `event.keyCode` (letters 65 to 90, digits 48 to 57, F1 to F12 from 112), never from `event.key`. Refuse a letter or digit without a modifier, and refuse Ctrl+Alt chords with a message that they are AltGr on this layout. `change_shortcut` unregisters the old one and registers the new; a shortcut Windows refuses (already taken) reports so and keeps the old one.
3. The handler: if the window is visible and in front, hide it; else show it, focus it, and emit `focus-search`, which focuses the search field and selects its text.
4. Start with Windows: the autostart plugin with `--in-tray`; a launch with that argument keeps the window hidden. Release builds only.
5. Tray: the tooltip says how many runs are in progress; the menu is Show, one item per run in progress (shows its tab), Quit. Rebuild the menu on `run-changed`.
6. Quit with runs in progress: a dialog naming them, with Stop Runs and Quit, and Cancel. Then `stop_all` and exit.
7. Escape: closes an open menu or modal first; then clears a non-empty search; then hides the window. Never while a terminal has the focus.
8. A run that ends while the window is hidden or not in front sends a notification: the entry's name line as the title; "Succeeded in 12 s" or "Failed with exit code 1 after 3 s" as the text. None for Stop, Detached or cancelled.
9. First run (no root): the empty state with Add Folder…, then Set Shortcut… and Start with Windows, each skippable.
10. Settings → Shortcut and Start with Windows.

### Acceptance

1. The chosen shortcut shows the window with the search focused from any app, and hides it when pressed again.
2. A shortcut already taken is refused with a message and the old one still works.
3. A Ctrl+Alt chord is refused.
4. A run ending while the window is hidden notifies; Stop doesn't.
5. The tray lists a run in progress, and its item shows that tab.
6. Quit during a run asks, and Stop Runs and Quit leaves no process.
7. After `Scripts\Build.cmd`, the release exe started with `--in-tray` shows only its tray icon.

---

## M8 Appearance, Keyboard and Release

**Goal:** finish v1: appearance settings, the keyboard, an install script, and version 0.1.0.

### Build

1. Appearance: Tsundoku's `appearance.rs`, `theme.ts`, settings types and the Appearance settings UI. `Accent` starts with Blue as the default (the tokens from M0), then Tsundoku's own presets with Indigo as one of them, then Custom with Windows' color dialog. `[data-accent]` blocks in `index.css` as Tsundoku's.
2. The terminal follows the theme: `terminalTheme.ts` gives the palette for the current theme, and a theme change updates every open terminal's `options.theme`.
3. Keyboard, all by `event.keyCode`. **Checkpoint:** show Fuzen this table before building it.

   | Keys | Does | When |
   | --- | --- | --- |
   | Typing a character | Focuses the search and types there | Focus in the list or sidebar |
   | Ctrl+F | Focuses the search | Not in a terminal |
   | Arrow keys, Enter | Move the selection, run | Search or list |
   | Ctrl+Tab, Ctrl+Shift+Tab | Next, previous run tab | Anywhere |
   | Ctrl+Shift+F | Find in the terminal's output | In a terminal |
   | Ctrl+Shift+W | Closes a finished run's tab | In a terminal |
   | Ctrl+Shift+J | Collapses or expands the terminal panel | Anywhere |
   | Escape | As M7 says | Not in a terminal |

   In a terminal, only chords with Ctrl+Shift, and Ctrl+Tab, belong to the app; everything else reaches the script.
4. Tooltips on every icon-only control, the same text as its `aria-label`; keyboard focus rings; `aria-pressed` and `aria-current` where the workspace `DESIGN.md` asks for them.
5. Performance pass, with numbers written in `AGENTS.md`: the scan of `Coding` cold and warm, the time from the shortcut to a painted window, idle memory. If a root ever lists more than 500 rows, add row virtualization with `@tanstack/react-virtual` as Kotodama does.
6. **Done differently** (Fuzen's choice, 2026-12-08): the existing `Scripts\Terminal Control Center - Build-Portable.cmd` is the install, into `D:\Apps\Fuzen\Terminal Control Center`, and adds the Start menu shortcut; `Scripts\Uninstall.cmd` is as below. As first planned: `Scripts\Install.cmd`, after `Apps\Icon Picker\Scripts\Install.cmd`: builds the release exe, asks before closing a running copy (its runs would end), copies the exe to `%LocalAppData%\Programs\Terminal Control Center`, makes a Start menu shortcut, and starts it. `Scripts\Uninstall.cmd` removes those and the startup entry, keeping the data folder.
7. Replace the placeholder icon if Fuzen has provided one.
8. Finish `FEATURES.md`, `DESIGN.md`, `AGENTS.md` and the Koma checks; in `TODO.md`, tick nothing (its items are all after v1); set PROJECT.md aside as the original spec, as Tsundoku's `AGENTS.md` introduction does.
9. Version `0.1.0`: a minor release that folds the `0.0.x` entries, per the workspace's changelog rule.

### Acceptance

1. Light, Dark and Auto each restyle the whole window, the title bar and open terminals at once.
2. Every accent preset and a custom color apply to primary buttons, focus rings and the favorite star.
3. Each shortcut in the table works on Fuzen's layout, and `Ctrl+C`, `Ctrl+R`, `Ctrl+L` and `Ctrl+D` still reach a shell in a terminal.
4. `Scripts\Install.cmd` installs and starts the app; it appears among Windows' startup apps once Start with Windows is on.
5. The installed app and a development build run side by side with separate data.
6. Everything in PROJECT.md → In Scope can be done in the installed app. Walk the list one item at a time.

---

## Known Risks

| Risk | Where it is handled |
| --- | --- |
| The pseudo-console's output never ends, or loses its last lines | M1, the waiter's order; spike S2 |
| A child escapes its Job Object | M1 warning; spike S3 |
| `sudo` inline doesn't work in the app's terminal | Spike S5; M6 falls back to the external window, and `TODO.md` has the elevated helper |
| `cmd` splitting an unquoted path | M3 guard |
| A default action running a script meant to be edited | M3, `edit` verb only |
| The app overwriting a `.tcc.toml` it couldn't parse | M4, writes refused until it parses |
| Build folders flooding the watcher | M4, events dropped by folder name first |
| Tests writing to the real registry | M6, `HKCU\Software\TerminalControlCenterTest` only |
| A shortcut that is AltGr on Fuzen's layout | M7, Ctrl+Alt refused, keys read by virtual key |
