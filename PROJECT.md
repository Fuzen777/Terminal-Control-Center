---
type: General Documentation
---
# Terminal Control Center

> [!note]
> The original v1 spec, kept as it was written. v1 shipped as 0.1.0 on 2026-12-08; [FEATURES](./FEATURES.md) says what the app does now, and [AGENTS](./AGENTS.md) how it is built.

> [!abstract]
> A Windows tray app (Tauri 2) that lists every script and task found under the folders it is given (PowerShell, batch, registry files, npm scripts and more), says what each one does from the script's own header comment, and runs them in terminals inside its own window. A global shortcut shows it; Favorites, Recent and Most Used keep the common ones one keystroke away.

## Goal

The Coding folder holds about 117 shell scripts (`.ps1`, `.cmd`, `.bat`, `.reg`, `.vbs`, `.ahk`, `.sh`) and about 55 npm scripts across some thirty projects (counted on 2026-11-25), and the number keeps growing. Finding the right one means remembering which project has it and what it is called (about 25 files are named `Build.ps1`), and each run opens its own console window.

Terminal Control Center is the one place to find a script, read what it does, and run it, with every run in a tab of the same window.

## Resolved Decisions

| Decision | Choice | Rationale |
| --- | --- | --- |
| Name | Terminal Control Center | User's choice |
| Stack | Tauri 2: Rust core, React + TypeScript + Tailwind UI | User's choice. Electron is excluded (the app must be fast and stand alone). Same stack as Tsundoku, so its primitives and the shared DESIGN.md carry over, and xterm.js is a mature terminal |
| Runs | A real pseudo-console per run, shown in xterm.js | User's choice: prompts, Ctrl+C, colors and progress bars must work (`Deploy.cmd` asks for confirmation, `Dev.cmd` scripts run until stopped) |
| Access | Lives in the tray, starts with Windows, a global shortcut shows the window | User's choice: the window appears at once and runs continue while it is hidden |
| Sources | Every script type is a provider that can be switched off, and a provider that is off costs nothing | User's choice: as many types as possible without crowding the list |
| Roots | Several, from v1 | User's choice. Entries are keyed by root and relative path from the start, so no migration later |
| Authored config | A `.tcc.toml` file at each root, or in the app's data folder for a root that shouldn't hold one | User's choice: versioned with the folder, backed up with it, survives a reinstall and a move, and editable by hand or by an agent that adds a script |
| Elevation | Windows' `sudo` in inline mode; an external elevated window where `sudo` is off | User's choice for now. The goal is no external window at all: the app's own elevated helper is in [TODO](./TODO.md) |
| Confirm Before Running | On by default for every `.reg` and for names containing deploy, publish, release, delete, remove or uninstall | Agreed: Enter on the top search hit runs it, so the dangerous ones need a second step |
| Registry files | Snapshot before each import, Undo, and a live Applied status in v1; a Registry Changes view later | User's choice. Windows has no list of default values, so the app records what it replaces |
| UI primitives | Copied once from Tsundoku; no shared package | User's choice: each app is its own repository, and a package is more hassle than it solves |
| Signature color | Blue: Fill `#155dfc`, Text `#51a2ff`, with Tsundoku's accent picker | User's choice: red, green and amber are run statuses here, and blue is far from all three |
| Later features | Argument forms, sequences, dev-server awareness, drop targets, saved output, missing-interpreter warnings, Registry Changes view | Agreed: wanted, not in v1. Listed in [TODO](./TODO.md) |

## Assumptions

Defaults taken without asking. Each one can be overridden.

### Stack and Structure

- The project is its own git repository, like the other apps. All code is in a `terminal-control-center/` subfolder; docs and `Scripts\` are at the project root.
- A Rust workspace as in Tsundoku: a `core` crate with the UI-free logic and its tests, and `src-tauri` for the shell.
- UI: React, TypeScript, Vite, Tailwind, TanStack Query, lucide-react, and xterm.js with its WebGL, fit and search addons.
- Crates: `portable-pty` (the pseudo-console), `windows` (Job Objects, the registry), `ignore` and `notify` (walking and watching folders), `toml_edit` (config writes that keep comments and order), `rusqlite` (history and cache).
- Tauri plugins: tray icon, global shortcut, autostart, single instance, window state, notification, and `window-vibrancy` for Mica.
- Windows only: the pseudo-console, the registry and Job Objects are Windows features.
- A personal tool: no installer and no updater in v1. `Scripts\Install.cmd` copies a release build to its install folder, as Icon Picker does.
- A development build has its own identifier and data folder, never registers autostart, and uses its own shortcut, so it can run beside the installed copy.

### Index

- Folders never entered: `node_modules`, `.git`, `target`, `dist`, `.venv`, `venv`, `__pycache__`, `obj`, `.vscode-test`. Each root adds its own ignore globs. `.gitignore` is not used as a filter, since it would also drop ignored folders that hold wanted scripts.
- A project's name is the first folder levels under its root: two for the Coding folder (`Apps › Tsundoku`). Each root sets how many.
- An entry's name is its file name without the extension, or the task's name for npm, Cargo and .NET. It shows as Project › Name, with the folders between the two when there are any (`Game Mods › Enshrouded › My Mods › Grimoire › Build`). A folder named `Scripts`, and one that repeats the project's name (`Kotodama\kotodama`), are left out.
- PowerShell, batch, registry, VBScript, AutoHotkey, npm and custom commands are on at first; Bash, Python, Cargo and .NET are off until switched on in Settings → Sources.
- A `.py` file is listed only when it has a `if __name__ == "__main__":` line or sits in a folder named `scripts` or `tools`. Test files never are.
- A `Cargo.toml` under a workspace's own `Cargo.toml` gives no entries of its own.
- A `.cmd` or `.bat` that only calls a `.ps1` beside it and passes no arguments of its own is folded into that `.ps1`'s entry. A wrapper that adds arguments stays its own entry.
- npm lifecycle scripts (`predev`, `postbuild`…) are hidden: they run with their main script.
- Roots can't be nested in one another.

### Descriptions

The first sentence is the summary shown in the list; the whole block shows in the details.

| Type | Source |
| --- | --- |
| PowerShell | `.SYNOPSIS`, with `.DESCRIPTION` as the rest; else the leading `#` lines |
| Batch | The leading `rem` or `::` lines, past `@echo off`, `setlocal` and `title` |
| Registry | The leading `;` lines; else a generated line naming the keys it writes |
| VBScript, AutoHotkey | The leading `'` or `;` lines |
| Bash | The `#` lines after the shebang |
| Python | The module docstring; else the leading `#` lines |
| npm | A built-in list for common names (dev, build, test, lint, preview, format); the command line always shows |
| Cargo, .NET | Stock entries (build, check, test, run…) with stock descriptions |
| Custom command | Written by the user |

### Runs

| Type | Runs as | Default mode |
| --- | --- | --- |
| PowerShell | `pwsh -NoProfile -ExecutionPolicy Bypass -File`; `powershell` 5.1 per entry | Terminal |
| Batch | `cmd /d /c` | Terminal |
| Registry | `reg import` | Elevated when the file touches anything outside `HKEY_CURRENT_USER`, else Terminal |
| VBScript | `wscript`; `cscript //nologo` in Terminal mode | Detached |
| AutoHotkey | AutoHotkey | Detached |
| Bash | Git Bash's `bash` | Terminal |
| Python | `py`; `python` per entry | Terminal |
| npm, Cargo, .NET | The tool's command, in the manifest's folder | Terminal |
| Custom command | `pwsh -NoProfile -Command` | Terminal |

- A script runs from its own folder unless its entry sets another.
- Each run gets the environment read fresh from the registry, so a PATH changed after sign-in is seen without restarting the app.
- A finished run's output stays until its tab is closed. Each run keeps a bounded scrollback.
- Most Used counts runs; Recent orders by last start.

### Look

| Declaration | Choice |
| --- | --- |
| Signature color | Blue: Fill `#155dfc`, Text `#51a2ff`. Settings → Appearance → Accent Color as in Tsundoku, with Blue as the default |
| Density | Compact |
| Icon set | lucide |
| Touch support | No |
| Themes | Dark and light, following Windows by default, as in Tsundoku: the copied tokens carry both |
| Deviations | Tsundoku's Windows 11 layout (Mica, title bar drawn by the app). The terminal's ANSI colors are the script's own output, not design tokens; it has one palette per theme |

## Scope

### In Scope

1. Several roots, each with its ignore globs, project depth and config location.
2. Providers for PowerShell, batch, registry, VBScript, AutoHotkey, Bash, Python, npm, Cargo and .NET, each switched on or off; a provider that is off is never scanned or parsed.
3. Custom commands.
4. Descriptions read from each script's header, with an override.
5. Favorites, Running, Recent, a Root › Category › Project tree, sorting by Recent, Most Used or Name, and search.
6. Runs in terminal tabs, several at once: Stop (the whole process tree), Rerun, exit code, duration.
7. Run modes: Terminal, Detached, Elevated.
8. Per-entry settings: display name, description, hidden, argument presets, working folder, run mode, interpreter, Confirm Before Running.
9. Registry files: snapshot before import, Undo, and the Applied, Not Applied or Partly status.
10. Tray icon with the running count, global shortcut, start with Windows, a notification when a run ends while the window is hidden.
11. Open in Editor, Reveal in Folder, Copy Command.
12. Settings: roots, sources, shortcut, start with Windows, theme, accent color.

### Out of Scope

- Everything in [TODO](./TODO.md): argument forms, sequences, dev-server awareness, drop targets, saved output, missing-interpreter warnings, the Registry Changes view, the elevated helper, unloading the WebView.
- Editing scripts in the app: Open in Editor hands the file to the editor.
- Scheduling: Task Scheduler does it.
- Other machines, and systems other than Windows.
- An installer and self-updates.

## Architecture

```mermaid
flowchart LR
    Roots["Roots and .tcc.toml"] --> Indexer
    Providers --> Indexer
    Indexer --> Cache[("tcc.db: index cache")]
    Indexer -->|Entries| UI
    UI -->|Run| Runner
    Providers -->|Spawn Spec| Runner
    Runner -->|Output| UI
    Runner --> History[("tcc.db: runs")]
    Runner -->|Before a .reg Import| Snapshots[("tcc.db: registry snapshots")]
```

### Core Components

| Module | Role |
| --- | --- |
| `roots` | The list of roots and each one's settings |
| `providers` | One module per type: the file patterns it claims, how a file becomes entries (with its description), and how an entry and its arguments become a spawn spec. A new type is one module |
| `index` | One parallel walk per root matching only the enabled providers' patterns; results cached by path, size and modified time, so a start re-parses nothing; a debounced watcher keeps it current; switching a type on scans that type alone |
| `config` | Reads and writes each root's `.tcc.toml`, keeping comments and order; finds entries whose script is gone |
| `runner` | A pseudo-console and a Job Object per run, the fresh environment, the scrollback, resizing, and the three run modes behind one interface |
| `registry` | Parses `.reg` files, reads the live values they touch, takes snapshots, builds the undo, computes the status |
| `history` | Runs and usage counts |
| `settings` | `settings.json` |

### UI Components

| Component | Role |
| --- | --- |
| Sidebar | Favorites, Running, Recent, then the tree of roots, categories and projects |
| Entry list | Search field, type filters, sort, the rows |
| Details dock | The selected entry: full description, path, command line, arguments and presets, its settings, its last runs |
| Terminal panel | One tab per run, each an xterm.js terminal fed from the runner |
| Settings view | Roots, Sources, Shortcut, Appearance |
| Primitives | Button, IconButton, Menu, ContextMenu, Popover, Tooltip, SegmentedControl, Field, toasts, window controls and the color tokens, copied from Tsundoku |

## Data and State

### Root Config

`.tcc.toml` at the root, or `roots\<root id>.toml` in the data folder when the root is set to keep it in the app. Paths are relative to the root, with forward slashes. A task inside a manifest is `path#name`.

```toml
ignore = ["Quartz/.vscode-test/**", "**/gradlew.bat"]

[types]
python = false

[entries."Apps/Tsundoku/Scripts/Check.cmd"]
favorite = true

[entries."Apps/Tsundoku/tsundoku/package.json#dev"]
name = "Dev Server"

[entries."Apps/Kotodama/kotodama/scripts/release.ps1"]
description = "Tags, pushes, builds, installs and restarts."
confirm = true
presets = [{ name = "Dry Run", args = "-DryRun" }]

[commands."Pull Workspace"]
run = "git pull"
folder = "."
description = "Fetches and merges the workspace repository."
```

| Key | Meaning |
| --- | --- |
| `ignore` | Globs left out of this root's index |
| `types` | Per-type overrides of the Sources setting, for this root |
| `entries.<path>` | `name`, `description`, `favorite`, `hidden`, `folder`, `mode` (`terminal`, `detached`, `elevated`), `interpreter`, `confirm`, `presets` |
| `commands.<name>` | `run`, `folder`, `description`, and the same `favorite`, `mode`, `confirm` |

The app writes the file only when the user changes one of these, and re-reads it first. Edits made by hand are picked up live.

### App Data

| File | Holds |
| --- | --- |
| `settings.json` | The roots (id, path, name, enabled, project depth, config location), the Sources switches, the shortcut, start with Windows, theme, accent color |
| `tcc.db` | The index cache, the runs (entry, arguments, mode, start, duration, exit code), the registry snapshots |

An entry's identity is its root's id, its relative path and its task name. A root keeps its id when its folder moves, so its history follows.

## Behavior and UX

### Showing the Window

1. The global shortcut shows the window with the search field focused and its text selected; pressed again, it hides the window.
2. The close button and Escape (with nothing open and the search empty) hide the window. The app keeps running in the tray.
3. The tray icon shows how many runs are in progress. Its menu: Show, the runs in progress, Quit.
4. Quit while runs are in progress opens a dialog naming them, with Stop Runs and Quit.
5. There is no default shortcut: on this PC's layout a Ctrl+Alt chord is AltGr. The first run asks for one.

### Finding an Entry

1. The sidebar lists Favorites, Running and Recent, then each root with its categories and projects.
2. The list sorts by Recent, Most Used or Name, and filters by type among the enabled ones.
3. Search matches the name, the project, the description and the path, across every root.
4. The arrow keys move the selection; Enter runs the selected entry.
5. Show Hidden reveals hidden entries so they can be restored.

### Entry Row and Details

1. A row shows the type's icon, Project › Name, the description's first sentence, the last run (status and when), a favorite star in the signature color, and Run.
2. Selecting a row opens the details dock: the full description, the path and the command line (monospace, selectable), the Arguments field with its presets and Save as Preset, the entry's settings, its last runs, and Open in Editor, Reveal in Folder, Copy Command.
3. An entry with Confirm Before Running turns its Run into a `danger` Confirm, which reverts on a click elsewhere. Enter needs a second Enter.

### Running

1. Each run opens a tab in the terminal panel: Project › Name, a spinner then a success or failure icon, the duration, and Stop, Rerun, Close. Success always shows an icon, never color alone.
2. Running an entry that is already running shows its tab. Run Another, in the row's menu, starts a second copy.
3. Stop ends the run's whole process tree at once.
4. With the terminal focused, keys go to the script. Ctrl+C copies when text is selected and interrupts otherwise; Ctrl+V pastes.
5. A Detached run opens no tab: a toast says it started, and the history records it without an exit code.
6. An Elevated run goes through `sudo` in its tab, after Windows' own prompt. Where `sudo` is off, it opens in an external elevated window and a toast says its output isn't captured, with how to enable `sudo`.
7. A run that ends while the window is hidden sends a Windows notification: the entry, succeeded or failed, the duration. A run the user stopped sends none.
8. The terminal panel resizes, collapses, and can take the whole content area.

### Registry Files

1. A `.reg` entry shows Applied, Not Applied or Partly, from comparing the file with the registry. Its action is Apply.
2. Before importing, the app records the current state of every value and key the file touches; for a key the file deletes, the whole key.
3. After the import it checks the result and shows a toast with Undo.
4. Undo Last Apply stays in the details while a snapshot exists. It puts back what was there and removes what wasn't. A value changed since the import is shown, and the app asks before overwriting it.
5. A file that only touches `HKEY_CURRENT_USER` imports without elevation.

### Custom Commands

New Command…, on a root or a project, asks for a name, the command, its folder and a description, and saves it in that root's config.

### Settings

1. **Roots**: add, remove, enable; each root's name, project depth, ignore globs, and where its config lives. Entries whose script is gone are listed with Relink and Remove. A root whose folder is missing shows as Missing; its history is kept.
2. **Sources**: each type on or off, with how many entries it has.
3. **Shortcut** and **Start with Windows**.
4. **Appearance**: theme, accent color.

### First Run

An empty state with Add Folder…, then the shortcut and Start with Windows.

## Edge Cases and Risks

- **`sudo` inside the pseudo-console** is unproven: the first thing to try when implementation starts. If it fails, Elevated runs use the external window until the helper exists.
- **Scripts written for double-click.** `delete-empty-folders.cmd` acts on its own folder and would delete inside `Windows Scripts`; drop targets expect a path. Confirm Before Running and the Arguments field cover them; hiding covers the rest.
- **Process trees.** A run joins its Job Object before it can start anything, so Stop and Quit leave nothing behind. Ctrl+C alone on a batch file asks "Terminate batch job (Y/N)?" and leaves `node` alive.
- **Paths with spaces, `&` and curly quotes** (`Quiver & Spellbook Fix`, `“New File” Collection.reg`): arguments are passed as a list, never glued into one command line, and `cmd /c` gets its own quoting.
- **A batch file whose whole path has no space but has `&`, `^`, `%`, `!` or a parenthesis** can't be passed to `cmd` safely: the run is refused with a message asking to rename the file or folder. A path with a space is quoted and runs.
- **Open in Editor never uses a script's default action**, which would run a `.cmd` or import a `.reg`: it asks Windows for the file's editor, else opens Notepad.
- **A `.reg` file that is all comments** (`“New File” Collection.reg`) has nothing to apply: its row says so and has no Apply.
- **A global shortcut with Ctrl+Alt** is AltGr on this PC's layout and is refused.
- **Build folders under a root** (`D:\Dev\tsundoku\target`) flood the watcher: events from excluded folders are dropped before anything else reads them.
- **A hidden window is throttled** by WebView2: output is buffered in the core and replayed when the window shows.
- **Two writers on `.tcc.toml`**: the app re-reads before each write and writes only the keys it changed.
- **`HKEY_CLASSES_ROOT` is a merged view** of the machine and user classes: a snapshot reads through the same view the import writes through.
- **`.reg` files come in two encodings** (UTF-16 with a byte-order mark, and the older `REGEDIT4`) and several hex-encoded value types.
- **Snapshots exist only for imports made in the app.** A file applied earlier shows its status but has no original to return to. Registry changes made inside a `.ps1` or `.cmd` aren't tracked.
- **A missing interpreter** (AutoHotkey, Git Bash) fails the run with a message naming what to install.
- **Keyboard layout.** The app's Ctrl shortcuts use Windows virtual keys, per the workspace rule, and never take a key from the terminal that the script needs.
- **Hundreds of vendored manifests** (`Quartz\.vscode-test` holds over a hundred `package.json`): the excluded folders and ignore globs keep them out, and the walk stays fast on a large root.

## Open Questions

None.
