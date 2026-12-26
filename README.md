# Shirei (指令)

*You wrote a script to save time.*
*Now you spend it looking for the script.*

My Coding folder had well over a hundred scripts scattered across some thirty projects, plus dozens of npm scripts on top of that. Finding the right one meant remembering which project held it and what I had called it – about twenty-five of them were named `Build` – and each run popped open its own console window.

Shirei (指令 : command, directive) pulls all of those into one Windows tray app. Point it at the folders where your scripts live : it lists them, reads what each one does from its own header comment, and runs them in real terminal tabs inside the same window.

Hit **Add Folder…** to add your first root, set a global shortcut, and explore from there. Below is a quick tour of what it covers ; [FEATURES.md](FEATURES.md) has the full breakdown if you want every detail.

*I daily-drive Shirei myself on Windows 11, with no outside user reports yet. Lighter-tested or experimental areas are noted in their sections below.*

## Finding Your Scripts

Add one or more root folders from the empty list or Settings → **Roots**. Each root has a **Project Depth** setting, so scripts show up with their project path (`Apps › Shirei › Check`) instead of a flat list of twenty `Check` files. Build and dependency folders (`node_modules`, `.git`, `target`, `dist`, `.venv`…) are skipped automatically, and a file watcher picks up added, renamed or edited scripts within a second.

Descriptions come straight from each script’s own header comment (`.SYNOPSIS` or `#` lines for PowerShell, leading `rem` or `::` lines for batch, docstrings for Python…).

- **Search and Type Filters** - Typing anywhere in the list or sidebar jumps straight into search across names, folders, descriptions and paths from all roots. The **Types** button beside it filters by script type : left-click cycles include, exclude and off, and right-click solos one type.
- **Favorites, Recent and Virtual Folders** - Star scripts you reach for often, sort by Recent, Most Used or Name, or group related scripts across different roots into **Virtual Folders** (by hand, by glob rules, or both) without moving any files on disk.

## Script Types

Each type is a toggle in Settings → **Sources**, and anything switched off is never scanned or read.

- **On by Default** - PowerShell (`.ps1`), Batch (`.cmd`, `.bat`), Registry (`.reg`), VBScript (`.vbs`), AutoHotkey (`.ahk`) and npm (`package.json`). *VBScript and AutoHotkey are lightly tested so far.*
- **Opt-In** - Bash (runs through Git Bash, never WSL), Python (only lists runnable scripts – files with `if __name__ == "__main__":` or sitting in a `scripts` or `tools` folder, never tests), Cargo (workspace-aware, so member crates don’t duplicate tasks) and .NET (`.sln`, `.slnx`, `.csproj`). *These four are lightly tested or untested so far ; report if anything misbehaves.*

A `.cmd` or `.bat` wrapper that only launches the `.ps1` next to it (with no extra arguments) folds into that PowerShell entry instead of showing up twice. For one-liners that don’t deserve a script file of their own, right-click any root or project in the sidebar and pick **New Command…**.

## Running Scripts

Each run opens in a real terminal tab along the bottom of the window, with colors, interactive prompts, `Ctrl+C`, copy/paste, clickable web links and **Find in Output** (`Ctrl+Shift+F`). Closing the window hides Shirei to the tray while your runs keep going and keep their output.

- **Stop Means Stop** - Every run lives inside a Windows Job Object, so **Stop** ends the script and every child process it started at once instead of leaving `node` or build tools behind. Scripts that finish on their own release their children – an app a script launched keeps running after the tab ends.
- **Ongoing Scripts and Tab Reuse** - Long-running tasks like `dev`, `serve` or `watch` are detected automatically (and refined from your run history) so their tabs close without asking. Running an entry that already has a finished tab reuses it ; if it’s still running, Settings → **Runs** lets you choose whether to ask, focus the tab, restart it or open another.
- **Run Modes** - Entries run in a **Terminal** tab by default, **Detached** (no window or tab, outliving the app – the default for VBScript and AutoHotkey), or **Elevated** as administrator. With Windows’ built-in `sudo` set to **Inline** (Settings → **System → For Developers**), elevated scripts stay in their tab ; otherwise they open in a separate administrator console window.
- **Arguments and Details** - The right-side inspector remembers your last arguments, saves reusable presets, previews the script read-only, and turns PowerShell `param(...)` blocks into switches and fields synced with the command line.
- **Confirm Before Running** - On by default for `.reg` files and anything named `deploy`, `publish`, `release`, `delete`, `remove` or `uninstall`, since pressing **Enter** runs the top search hit.
- **Tray and Global Shortcut** - Pick a global shortcut in Settings → **Background** to summon or hide Shirei from any app with search focused, enable **Start with Windows**, and get desktop notifications when a run finishes while the window is away.

## Registry Files

Shirei compares each `.reg` file against the live Windows registry and marks it **Applied**, **Not Applied** or **Partly Applied**. Files that touch anything outside `HKEY_CURRENT_USER` run Elevated by default.

Before importing, Shirei snapshots every value and key the file writes – including whole keys it deletes. Afterward, **Undo** appears in the toast and stays available as **Undo Last Apply** in the details pane ; if another app changed any of those values since, Shirei lists the conflicts before overwriting them. Only imports run through Shirei have snapshots.

*Registry snapshots and Undo are lightly tested so far – keep a backup before touching anything critical, and please report if a `.reg` edge case behaves oddly.*

## Per-Root Config

Favorites, overrides, argument presets, ignore globs and custom commands live in a `.shirei.toml` file at the top of each root (or inside Shirei’s data folder via Settings → **Roots → Keep Config in the App**).

Hand edits apply live within a second, and Shirei only writes the keys you changed and keeps your comments and formatting intact for clean Git diffs. Moved or renamed scripts show up as orphans in Settings → **Roots**, where you can relink them.

## Technical

### Install

Grab either build from the [latest release](https://github.com/Fuzen777/Shirei/releases/latest) :

- **Installer (`-setup.exe`)** - Installs for your account only (no admin rights), adds a Start menu shortcut and updates itself from GitHub releases.
- **Portable (`-portable.zip`)** - Extract anywhere and run `Shirei.exe` ; an empty `.portable.txt` next to `Shirei.exe` keeps settings, history and registry undo snapshots in a local `data` folder instead of `%LocalAppData%\io.github.fuzen777.shirei` (portable copies don’t self-update).

The app isn’t code-signed, so Windows SmartScreen warns on first run : choose **More info**, then **Run anyway**. You can open the active data folder anytime from Settings → **About → Open Data Folder**.

### Requirements

- Windows 11, 64-bit. Windows 10 should work, though I haven’t tested it.
- Scripts run with whichever interpreter they need on your `PATH` (PowerShell 7 `pwsh` by default, Git Bash for `.sh`, `py` for Python, `npm`, `cargo`, `dotnet`, AutoHotkey…). PowerShell and Python interpreters can be overridden per entry.

### Known Limitations

- Capital letters typed with **Shift** don’t answer batch `choice` prompts inside a terminal tab (lowercase works).
- Batch files whose own filename contains `%` or `^` (or `&`, `(`, `)`, `,`, `;`, `=` without spaces) are refused with a message because `cmd` misreads them ; folder names don’t matter.

### Building

Requires [Rust](https://rustup.rs/) (MSVC), [Node.js](https://nodejs.org/) and Visual Studio’s C++ build tools.

```powershell
cd shirei
npm install
npm run tauri dev
```

`Scripts\Check.cmd` runs formatting, Clippy, Rust tests, TypeScript, ESLint and Vitest ; `Scripts\Build.cmd` builds the release binary (`Shirei.exe`).

## Credits and License

Built with [Tauri](https://tauri.app/), [xterm.js](https://xtermjs.org/), [portable-pty](https://crates.io/crates/portable-pty) and [lucide](https://lucide.dev/).

Shirei is licensed under [MIT](LICENSE).
