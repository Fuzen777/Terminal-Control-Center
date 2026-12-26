---
type: Features
---
# Features

> [!abstract]
> What the app does today. [PROJECT](./PROJECT.md) is the original v1 spec, kept as it was written.

## Window

- **A Windows 11 window**: optional Mica or Acrylic backdrop (default Solid), its own title bar with Minimize, Maximize (Snap Layouts on hover) and Close, and its size, position and maximized state kept from one start to the next.
- **Theme button**: in the title bar, before Minimize, a sun, moon or half of each for Light, Dark or Auto. A click switches between light and dark from the theme shown; a right-click goes back to Auto. It changes Settings → Appearance's theme.
- **Lives in the tray**: Close, or Escape with nothing left to clear, hides the window and the app keeps running; the tray icon (a click, or Show in its menu) brings it back. Its tooltip counts the runs in progress, its menu lists them (picking one shows its tab), and Quit asks first while runs are in progress, naming them.
- **Global shortcut**: picked in Settings → Background by pressing it. It brings the window up from any app with the search focused and selected; pressed again, it hides it. Ctrl+Alt chords (AltGr) and chords another app holds are refused.
- **Start with Windows**: the installed app starts at sign-in, in the tray.
- **Notifications**: a run that ends while the window is away notifies you through the shared desktop stacking overlay (or Windows Native / Off, configured in Settings → Notifications along with screen corner, countdown bar, sound cue, and run outcome toggles); a run you stopped stays quiet. In-app toasts share one bottom-right stack with hover pause and optional history, and a title-bar bell opens the Notifications history drawer (including alerts suppressed during fullscreen or Do Not Disturb).
- **First steps**: after the first folder, a card offers the shortcut, then Start with Windows, each skippable.
- **One copy at a time**: starting it again brings the running window to the front.
- **Appearance**: Settings → Appearance picks the theme (Auto follows Windows, or Light, or Dark), the window backdrop (Mica on Windows 11, Acrylic on Windows 10 v1809+, or Solid; default Solid, switched live with firmer content/card surfaces under Acrylic so text and terminals stay readable over bright windows), and the accent color (Blue, Indigo, Teal, Green, Amber, Rose, Purple, or Custom Color… from the shared `@fuzen/ui` popover with a saturation/brightness square, hue slider, HEX/RGB/HSL inputs, smart copy/paste, split preview swatch, and live preview), each taken at once. The window, its title bar and backdrop, and every open terminal (One Half Light or One Half Dark) follow. The accent colors primary buttons, focus rings, links and the favorite star.
- **Settings** sits centered in the window, at most 768 px wide. Its last section, About, shows the What's New row (opening the full changelog or toggling auto-open after updates), the version, and the data folder (settings, run history, registry undo files), with Open Data Folder.
- **Tooltips**: hovering a control, or reaching it with the keyboard, shows the app's own tooltip, with its shortcut as key caps (Collapse **Ctrl** **Shift** **J**). A name, path or title cut short shows in full in its tooltip only while it is cut short.
- **Install**: `Scripts\Shirei - Build-Portable.cmd` builds the app, swaps it into `D:\Apps\Fuzen\Shirei` (a copy running quits first, unless runs are in progress), starts it, and adds Shirei to the Start menu. `Scripts\Uninstall.cmd` removes the shortcut, the startup entry and the install folder; the settings, history and snapshots stay.

## Keyboard

All shortcuts work by key position, whatever the keyboard layout types there.

| Keys | Does | Where |
| --- | --- | --- |
| Typing a character | Goes to the search, which takes the keyboard | The list or the sidebar |
| Ctrl+F | Focuses the search, its text selected | Anywhere but a terminal |
| Arrows, Home, End, Enter | Move the selection, run it | The search or the list |
| Ctrl+Tab, Ctrl+Shift+Tab | The next or previous run tab, opening the panel | Anywhere |
| Ctrl+Shift+F | Find in Output: Enter for the next match, Shift+Enter for the one before, Escape to close | A terminal |
| Ctrl+Shift+W | Closes a finished or ongoing running tab | A terminal |
| Ctrl+Shift+J | Collapses or expands the terminal panel | Anywhere |
| Escape | Closes a menu or dialog, clears the search, then the selection, then hides the window | Anywhere but a terminal |

In a terminal, only Ctrl+Tab and Ctrl+Shift chords belong to the app: every other key (Ctrl+C, Ctrl+R, Ctrl+L, Ctrl+D, Escape…) reaches the script. Ctrl+Shift+V pastes as Ctrl+V does.

## Runs

- **Terminal tabs**: each run has a tab in the panel along the bottom of the content area, showing whether it's running, succeeded, failed or was stopped (an icon, with the exit code on hover) and how long it ran.
- **A real terminal**: colors, typing, arrow keys and history, Ctrl+C to interrupt (or to copy when text is selected), Ctrl+V to paste, and the program's layout follows the panel's size. Web URLs (`http://`, `https://`, including soft-wrapped URLs with trailing punctuation trimmed) and OSC 8 terminal hyperlinks (`http:`, `https:`, `mailto:`) are clickable on left-click (ignored while dragging a text selection) with a hover tooltip showing the destination URL; unsafe schemes are blocked.
- **Stop, Rerun, Close**: Stop ends the run and everything it started at once; Rerun starts a finished run again in its tab; Close removes a finished tab (or stops and closes a running ongoing tab). Middle-clicking a finished or ongoing running tab closes it immediately; middle-clicking a finite running tab asks before stopping and closing it. Tray Quit and portable-publish checks still wait/ask while any run is live.
- **Panel layout**: drag its top edge to resize it, collapse it to its tabs (Ctrl+Shift+J), or maximize it over the content area. It stays that way between starts.
- **Find in Output**: the search button over a terminal (or Ctrl+Shift+F in it) finds text in its output, selecting each match in turn.
- **Nothing lost, nothing left behind**: a run keeps going and keeps its output while the window is hidden; quitting the app ends every run.
- **Command field** (development builds only): a command line typed above the panel runs with `cmd` in the home folder.

## Entries

- **Folders to search**: Add Folder… (in the empty list or Settings → Roots) adds a folder as a root. Its PowerShell scripts, batch files and npm scripts show in the list within about a second, skipping `node_modules`, `.git`, `target`, `dist`, `.venv`, `venv`, `__pycache__`, `obj` and `.vscode-test`. A folder inside a root, or holding one, is refused with a message.
- **What each one does**: a row shows the type's icon, where the entry sits then its name (`Game Mods › Enshrouded › My Mods › Grimoire › Build`), and the first sentence of its description, from the script's own header (`.SYNOPSIS`, leading `#`, `rem` or `::` lines) or, for npm, a description of the usual script names. The full description shows on hover.
- **Browsing**: the sidebar lists All Entries, Favorites (the starred entries, with their count), Running (the entries in progress, with their count) and Recent (the last 15 entries run), then Virtual Folders (app-wide groups across roots combining manual picks with optional case-insensitive glob pattern rules, stored in `settings.json`; create with `+`, right-click to Edit…, Rename or Delete without touching any scripts, and assign entries from their right-click menu or Details panel, with `Remove from <Folder>` on manually added entries inside a virtual folder view; hidden entries stay hidden unless Show Hidden is on), then each root's categories and projects; picking one narrows the list to it. A dotted guide line runs down each nesting level, so what sits under what reads at a glance.
- **Sorting**: Recent (latest run first, entries never run after the others by name), Most Used (most runs first) or Name, remembered between starts.
- **Search**: every word typed must be found in the name, the folders, the description or the path, across every root; the best matches come first. Escape or clearing the field brings the list back.
- **Type filters**: a compact **Types** popover button beside the search bar (with a count badge when filtered; right-click to clear) opens a checklist with **All**, each script type's icon and matching entry count, tri-state left-click toggling (`include` / `exclude` / off), right-click **Solo**, and a footer summary with **Clear**. Active filters appear inline as chips beside the button (include chips subtly accent-tinted, exclude chips dashed and struck through; right-click flips include/exclude, `×` or middle-click removes). Filters persist between starts.
- **Fast starts**: the folders are scanned again at every start, reading only the files that changed; Scan Folders Again (the refresh button) does it on demand.
- **Last run**: a row shows how its latest run went (an icon: check, cross, stop sign, or a spinner while it runs) and when ("3 min ago"); its hover text adds how many times it ran.
- **Settings → Roots**: each root's name, Enabled, Project Depth (how many folder levels name a project, 0 to 4, or All: every folder down to the script's, leaving out a last `Scripts` folder and a folder repeating the one above it) and Remove (pressed twice).

## Script Types

- **PowerShell, batch, registry files, VBScript, AutoHotkey and npm** are listed from the start; **Bash, Python, Cargo and .NET** once switched on in Settings → Sources. Each row of Sources is a checkbox with how many entries the type has; a type that is off is never searched for or read, and switching one rescans every root.
- **Descriptions**: a registry file's leading `;` lines (else a sentence naming its first key and how many values it sets), VBScript's leading `'` lines, AutoHotkey's leading `;` lines (past `#Requires` and `#SingleInstance`), Bash's `#` lines after the shebang, Python's module docstring (else its leading `#` lines), and stock descriptions for Cargo and .NET tasks.
- **Python** lists only scripts meant to be run: a file with an `if __name__ == "__main__":` line, or one sitting in a `scripts` or `tools` folder. `test_*.py`, `*_test.py` and `conftest.py` never show.
- **Cargo** gives `build`, `check`, `test`, `clippy` and `fmt`, and `run` for a crate with a `[[bin]]` or a `src/main.rs`. A `Cargo.toml` inside a workspace gives nothing: the workspace's own lists the commands once.
- **.NET**: a solution (`.sln`, `.slnx`) gives `build` and `test`; a project (`.csproj`) whose output is a program gives `run`.
- **Wrappers fold**: a `.cmd` or `.bat` that does nothing but start the `.ps1` beside it (`powershell … -File "%~dp0Restart Explorer.ps1"`, optionally passing `%*`) is left out when that script is listed. One that passes arguments of its own (`-Visible`) stays.

## Root Config

- **Settings that live with the scripts**: an entry's settings are kept in its root's `.shirei.toml`, at the root's top (or in the app's data with Settings → Roots → Keep Config in the App). Existing `.tcc.toml` files are still read as a fallback until edited or renamed. The app writes only the key that changed, keeping the file's comments and order, and removes a key set back to its default and a table left empty, so `git diff` shows just the change.
- **Hand edits apply live**: editing `.shirei.toml` (or a fallback `.tcc.toml`) by hand changes the list within a second. A file that doesn't parse is never overwritten: its last good settings stay in use and a notice above the list gives the file, the line and the parser's message.
- **Favorites**: the star on a row (in the signature blue when on), or Add to Favorites in its right-click menu; Favorites in the sidebar lists them.
- **Entry settings**, in the details panel, saved as they change: Display Name and Description (in place of the file's own), Working Folder (relative to the root, or absolute), Interpreter for PowerShell (`pwsh`, PowerShell 7, unless set) and Python (`py` unless set), Run Mode (Terminal, Detached or Elevated; an AutoHotkey script is always Detached, a registry file never), Confirm Before Running, Ongoing Script and Hidden.
- **Ongoing Script**: detected automatically from word-boundary name/command/script heuristics (`dev`, `serve`, `watch`, `vite`, `tauri dev`, `nodemon`, etc.; never registry files) and refined by run history (promoted after 2+ Stopped / 0 Succeeded runs, demoted after 2+ Succeeded / 0 Stopped runs), with an editable checkbox in Entry Settings stored in `.shirei.toml` only when overriding the default. Running tabs of ongoing scripts show an ongoing note in their tooltip and close without prompting.
- **Confirm Before Running**: on by default for entries whose name or file says deploy, publish, release, delete, remove or uninstall; switching it off writes `confirm = false`. Run then turns into a red Confirm, which reverts on a click elsewhere; Enter needs a second Enter.
- **Hidden entries** leave the list, search and the sidebar's counts. Show Hidden in the toolbar brings them back, dimmed, with Show Again in their right-click menu.
- **Argument presets**: the bookmark beside the Arguments field lists the entry's presets (one fills the field), Save as Preset… and Remove for each.
- **Custom commands**: New Command…, in the right-click menu of a root, category or project in the sidebar, asks for a name, a command, a folder (the place right-clicked) and a description. The command runs with `pwsh -NoProfile -Command` in its folder, shows under the project its folder names, and has Edit Command… and Remove Command.
- **Watching**: every enabled root is watched; a script added, changed, renamed or deleted shows within about a second, without a rescan. Events under `node_modules`, `target` and the other skipped folders are dropped.
- **Settings → Roots** per root: Ignore Globs (one per line, such as `Old/**` or `**/gradlew.bat`, saved when the field is left), Keep Config in the App (moving the file; when both places have one, a dialog asks which to keep and renames the other with `.bak`), and Settings Without an Entry: settings whose script was moved, renamed or deleted, with Relink (to a file of the same name elsewhere, or of the same type in the same folder) and Remove.
- **Per-root types**: `[types]` in `.shirei.toml` (`python = false`) switches a type on or off for that root over Settings → Sources. There's no UI for it.

## Running Entries

- **Run from the list**: a row's Run button, Enter on the selected row (also from the search field, where a search selects its top hit) or a double-click runs the entry in a new tab titled with its name line (`Apps › Tsundoku › Check`). The arrow keys move the selection; Escape clears the search, then the selection.
- **Reusing tabs & already running**: running an entry that has a finished tab reuses that newest finished tab with its current settings and arguments (clearing its previous output and recording a new history row). When an entry is already running, Settings → Runs → When Already Running controls whether Run asks (Focus Existing Tab, Stop & Restart, or Run in New Tab, with Remember as Default), focuses the existing tab directly (when the button reads Show Run), stops and restarts in the same tab, or starts a new tab. Run Another always opens a fresh tab directly; registry files always focus their live import.
- **How each type runs**: PowerShell with `pwsh -NoProfile -ExecutionPolicy Bypass -File`, batch files with `cmd` from their own folder, npm scripts with `npm run` in their `package.json` folder (arguments after `--`), registry files with `reg import`, VBScript with `wscript` (Detached) or `cscript //nologo` (Terminal), AutoHotkey through its file association, Bash with Git Bash's `bash` (never WSL's), Python with `py`, Cargo with `cargo <task>` in the manifest's folder, .NET with `dotnet build`, `dotnet test` or `dotnet run --project` on the file.
- **Detached runs**: an entry whose Run Mode is Detached starts with no window and no tab, and keeps running after the app quits. A toast says "Started …"; its row and history show Started, with no exit code.
- **Elevated runs**: an entry whose Run Mode is Elevated runs as an administrator, after Windows' prompt. With `sudo` set to Inline (Settings → System → For Developers), it runs through `sudo` in its own tab like any other run, and Stop ends it. Otherwise it opens in an administrator's console window that pauses at its end, and a toast says its output isn't kept here; the history still gets its exit code. Declining Windows' prompt records the run as Cancelled and shows nothing more.
- **Missing programs**: a run whose program isn't on the PATH (read fresh, so a tool installed after sign-in is found) fails with a message naming what to install.
- **Details**: a full-height, resizable, collapsible right-side inspector beside both the entry list and the terminal panel so selecting entries never shifts the list or terminal vertically (its width and collapsed state persist between starts; on narrow windows it opens as an overlay drawer only while an entry is selected). It shows a quiet empty state when unselected, and for the selected entry shows a pinned compact header (title, type/status/Customized badges, favorite star, Run/Apply, and quick actions including Open in Editor/Edit Command…, Reveal in Folder, Copy Command, Run Another, and Undo Last Apply), followed by a single scrolling column with an anchored left `+`/`-` description toggle (summary vs full text), a contextual execution summary banner (runtime, working folder, run mode, confirm/ongoing/registry snapshot notes), Arguments with one-click preset pills (or a capped Registry Changes preview for `.reg` files), interactive PowerShell `param(...)` switches/fields synced bidirectionally with Arguments and the live command line, Batch positional hints (`%1`–`%9`, `%*`), Virtual Folders, a compact Command Line box with a `Show Path`/`Hide Path` toggle, the last five runs (with clickable `Use Args` chips when a past run carried arguments), and collapsible `Settings` and soft-wrapped line-numbered `Source Preview` sections (bounded read for scripts, inline command text for custom commands; both states persist between starts).
- **Arguments**: the field starts from the arguments of the entry's last run; Run, Enter and the row's Run all use what it holds. They are split as Windows splits a command line (`-Tag "v1 final"` is two arguments).
- **Right-click menu**: Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path.
- **Open in Editor** never runs the script: it opens it with its type's Edit action (Notepad for batch files, PowerShell ISE for `.ps1` on this PC), or Notepad when the type has none. **Reveal in Folder** shows the file, selected, in the default folder app.
- **History**: every run of an entry is kept (when, how long, exit code, how it ended, arguments), so Recent, Most Used and the last run survive restarts. A run the app was closed during counts as stopped.
- **Names `cmd` would misread**: a batch file named with `%` or `^`, or with `&`, `(`, `)`, `,`, `;` or `=` and no space, isn't run: a message names the character to rename. Folder names don't matter.

## Registry Files

- **Status**: each `.reg` row and its details show whether the registry already holds what the file writes: Applied, Not Applied or Partly Applied, read again each time the list is (after every run, every file change). A file whose every line is a comment shows Nothing to Apply and has no Apply.
- **Apply**: a registry file's Run reads Apply, and imports it with `reg import` in a tab. It asks first (Confirm Before Running is on by default for registry files), and runs Elevated by default when it writes anything outside `HKEY_CURRENT_USER`. Run Another isn't offered: one import at a time.
- **Snapshot**: before each import the app records what the registry held everywhere the file writes, including whole keys the file deletes. An import that changed nothing leaves no snapshot.
- **Undo**: after an apply, a toast says "Applied …" with Undo for ten seconds; Undo Last Apply stays in the details while an apply can be undone. Undo puts back each value's old data, deletes the values that didn't exist, restores deleted keys whole, and deletes a key the apply created unless something else was added to it since. It runs as a tab of its own, elevated when the file was. Each Undo goes one apply further back.
- **Changed since the apply**: when something the apply wrote has changed since, Undo first lists each key and value with what it holds now, with Undo Anyway and Cancel.
- Only imports made in the app have a snapshot: a file applied before shows its status, but Undo Last Apply appears only after an apply in the app.
