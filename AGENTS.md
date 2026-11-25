---
type: Agent Instructions
title: AGENTS
---

## Introduction

- Terminal Control Center is a Windows tray app (Tauri 2: a React + TypeScript UI over a Rust core) that lists the scripts and tasks found under the folders it is given, says what each does from its own header, and runs them in terminals inside its own window.
- [PROJECT.md](./PROJECT.md) is the spec and the source of truth for behavior. [Implementation Plan](<./DOCUMENTATION/Specs/Implementation Plan.md>) says how v1 is built, milestone by milestone; read its Conventions and Shared Design before any work. [TODO.md](./TODO.md) holds what comes after v1.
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
12. A change the checks can't confirm on their own gets an entry in [TESTING](./TESTING.md) in the same commit.

## Layout

| Path | Contents |
| --- | --- |
| `terminal-control-center/core` | `tcc-core`: `app_info` (what the UI reads at startup), `title_bar` (where the UI drew its maximize button, and the pointer's state on it), `windows_build` (Windows' build number, for xterm.js) |
| `terminal-control-center/src-tauri` | The Tauri app: `lib.rs` (plugins, the window, `app_info`, closing to the tray), `tray.rs` (the tray icon and its menu), `title_bar.rs` (the window over the UI's Maximize, for Snap Layouts), `tauri.conf.json`, `tauri.dev.conf.json`, `capabilities/`, `icons/` (`source.svg` is the placeholder icon's source) |
| `terminal-control-center/src` | The React UI: `App.tsx` (the window's layout), `main.tsx`, `api.ts`, `strings.ts`, `shortcuts.ts` (the window's keyboard handling and right-click menu), `errors.ts`, `undo.ts` (the toast's state), `motion.ts` (reduced motion, things opening and closing), `detailsDock.ts` (where the details panel goes), `components/` (the primitives copied from Tsundoku), `bindings/` (generated) |
| `Scripts` | `Dev.cmd`, `Check.cmd`, `Build.cmd` |
| `tests` | One-off and prototype scripts |
| `DOCUMENTATION/Specs` | The Implementation Plan |

## Building and Testing

| Script | What it does |
| --- | --- |
| `Scripts\Dev.cmd` | `tauri dev` with `tauri.dev.conf.json`: the identifier `io.github.fuzen777.terminal-control-center.dev` and the product name Terminal Control Center Dev, so a development build has its own single-instance lock, data folder and WebView data, and runs beside an installed copy. The UI reloads live; Rust changes rebuild and restart the app |
| `Scripts\Check.cmd` | `cargo fmt --check`, Clippy with warnings as errors, `cargo test` (which also regenerates `src/bindings`), then `tsc`, ESLint with no warnings allowed, and Vitest. Run it before every commit |
| `Scripts\Build.cmd` | The release build, `TerminalControlCenter.exe`, without an installer (`bundle.active` is `false`, and `--no-bundle`) |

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

## Verified Behaviour

Results of the Implementation Plan's spikes go here, from M1.
