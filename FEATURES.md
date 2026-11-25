---
type: Features
---
# Features

> [!abstract]
> What the app does today. The full v1 design is in [PROJECT](./PROJECT.md).

## Window

- **A Windows 11 window**: Mica, its own title bar with Minimize, Maximize (Snap Layouts on hover) and Close, and its size, position and maximized state kept from one start to the next.
- **Lives in the tray**: Close hides the window and the app keeps running; the tray icon (a click, or Show in its menu) brings it back, and Quit in its menu exits.
- **One copy at a time**: starting it again brings the running window to the front.

## Runs

- **Terminal tabs**: each run has a tab in the panel along the bottom of the content area, showing whether it's running, succeeded, failed or was stopped (an icon, with the exit code on hover) and how long it ran.
- **A real terminal**: colors, typing, arrow keys and history, Ctrl+C to interrupt (or to copy when text is selected), Ctrl+V to paste, and the program's layout follows the panel's size.
- **Stop, Rerun, Close**: Stop ends the run and everything it started at once; Rerun starts a finished run again in its tab; Close removes a finished tab.
- **Panel layout**: drag its top edge to resize it, collapse it to its tabs, or maximize it over the content area. It stays that way between starts.
- **Nothing lost, nothing left behind**: a run keeps going and keeps its output while the window is hidden; quitting the app ends every run.
- **Command field** (development builds only): a command line typed above the panel runs with `cmd` in the home folder.

## Entries

- **Folders to search**: Add Folder… (in the empty list or Settings → Roots) adds a folder as a root. Its PowerShell scripts, batch files and npm scripts show in the list within about a second, skipping `node_modules`, `.git`, `target`, `dist`, `.venv`, `venv`, `__pycache__`, `obj` and `.vscode-test`. A folder inside a root, or holding one, is refused with a message.
- **What each one does**: a row shows the type's icon, where the entry sits then its name (`Game Mods › Enshrouded › My Mods › Grimoire › Build`), and the first sentence of its description, from the script's own header (`.SYNOPSIS`, leading `#`, `rem` or `::` lines) or, for npm, a description of the usual script names. The full description shows on hover.
- **Browsing**: the sidebar lists All Entries, Favorites (empty until M4), Running (the entries in progress, with their count) and Recent (the last 15 entries run), then each root's categories and projects; picking one narrows the list to it.
- **Sorting**: Recent (latest run first, entries never run after the others by name), Most Used (most runs first) or Name, remembered between starts.
- **Search**: every word typed must be found in the name, the folders, the description or the path, across every root; the best matches come first. Escape or clearing the field brings the list back.
- **Type filters**: one toggle per type in the list, remembered between starts.
- **Fast starts**: the folders are scanned again at every start, reading only the files that changed; Scan Folders Again (the refresh button) does it on demand.
- **Last run**: a row shows how its latest run went (an icon: check, cross, stop sign, or a spinner while it runs) and when ("3 min ago"); its hover text adds how many times it ran.
- **Settings → Roots**: each root's name, Enabled, Project Depth (how many folder levels name a project, 0 to 4) and Remove (pressed twice).

## Running Entries

- **Run from the list**: a row's Run button, Enter on the selected row (also from the search field, where a search selects its top hit) or a double-click runs the entry in a new tab titled with its name line (`Apps › Tsundoku › Check`). The arrow keys move the selection; Escape clears the search, then the selection.
- **One run at a time, unless asked**: running an entry that is already running shows its tab (its Run button reads Show Run). Run Another, in the row's right-click menu, starts a second copy.
- **How each type runs**: PowerShell with `pwsh -NoProfile -ExecutionPolicy Bypass -File`, batch files with `cmd` from their own folder, npm scripts with `npm run` in their `package.json` folder (arguments after `--`).
- **Details**: selecting a row opens a panel under the list with the full description, the file's path and the command line (selectable), the Arguments field, Open in Editor, Reveal in Folder and Copy Command, and the last five runs (how each went, when, how long, with which arguments).
- **Arguments**: the field starts from the arguments of the entry's last run; Run, Enter and the row's Run all use what it holds. They are split as Windows splits a command line (`-Tag "v1 final"` is two arguments).
- **Right-click menu**: Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path.
- **Open in Editor** never runs the script: it opens it with its type's Edit action (Notepad for batch files, PowerShell ISE for `.ps1` on this PC), or Notepad when the type has none. **Reveal in Folder** shows the file, selected, in the default folder app.
- **History**: every run of an entry is kept (when, how long, exit code, how it ended, arguments), so Recent, Most Used and the last run survive restarts. A run the app was closed during counts as stopped.
- **Names `cmd` would misread**: a batch file named with `%` or `^`, or with `&`, `(`, `)`, `,`, `;` or `=` and no space, isn't run: a message names the character to rename. Folder names don't matter.
