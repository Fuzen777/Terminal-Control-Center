# Changelog

All notable changes to Terminal Control Center. Versions follow [Semantic Versioning](https://semver.org/): every change bumps the patch number, and a release bumps the minor or major number, folding in the patch entries since the previous release.

## 0.0.2 · 2026-11-25

### Added

- **Terminals in the window**: runs open as tabs in a panel along the bottom of the content area, with colors, typing, copy and paste, and resizing. Each tab shows its state (an icon) and how long it ran; Stop ends the run and everything it started, Rerun starts it again in the same tab, Close removes a finished one. The panel resizes by its top edge, collapses to its tabs, or fills the content area, and keeps that between starts.
- **Runs that survive the window**: output is kept while the window is hidden and shown in full when it comes back; ending the app ends its runs.
- **A command field** (development builds only) that runs a command line with `cmd`, until entries can be run from the list.

### Known Limits

- Capital letters typed with Shift don't answer `choice` (lowercase does). Tracked in TODO.

## 0.0.1 · 2026-11-25

### Added

- **The app's skeleton**: a Windows 11 window with Mica and its own title bar (Minimize, Maximize with Snap Layouts, Close), an empty sidebar and content area, and its size and position kept between starts.
- **The tray**: Close hides the window to the tray; the tray icon and its Show bring it back, and Quit exits.
- **One copy at a time**: a second start brings the running window to the front.
- **A placeholder icon**: a `>_` prompt in blue on a dark square.
