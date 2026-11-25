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
