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
- **Browsing**: the sidebar lists All Entries, Favorites, Running and Recent (empty until runs come from the list), then each root's categories and projects; picking one narrows the list to it. The list is sorted by name.
- **Search**: every word typed must be found in the name, the folders, the description or the path, across every root; the best matches come first. Escape or clearing the field brings the list back.
- **Type filters**: one toggle per type in the list, remembered between starts.
- **Fast starts**: the folders are scanned again at every start, reading only the files that changed; Scan Folders Again (the refresh button) does it on demand.
- **Settings → Roots**: each root's name, Enabled, Project Depth (how many folder levels name a project, 0 to 4) and Remove (pressed twice).
