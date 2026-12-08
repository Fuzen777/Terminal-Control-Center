# Changelog

All notable changes to Terminal Control Center. Versions follow [Semantic Versioning](https://semver.org/): every change bumps the patch number, and a release bumps the minor or major number, folding in the patch entries since the previous release.

## 0.0.9 · 2026-12-08

### Added

- **Global shortcut**: Settings → Background takes any chord pressed in its field (a letter, a digit or Space with Ctrl, Alt or Win; F1 to F12 alone or with modifiers). It brings the window up from any app with the search focused and its text selected, and pressed again hides it. Ctrl+Alt chords are refused (AltGr on this layout), and a chord another app holds is refused with the old one kept.
- **Start with Windows**: the installed app can start at sign-in, waiting in the tray (`--in-tray`). Development builds never register it.
- **Notifications**: a run that ends while the window is hidden or not in front sends a Windows notification with its name and "Succeeded in 12 s" or "Failed with exit code 1 after 3 s". A run you stopped sends none.
- **Tray**: the tooltip counts the runs in progress, and the menu lists them between Show and Quit; picking one shows its tab.
- **Quit with runs in progress** asks first, naming them, with Stop Runs and Quit.
- **First steps**: once a folder is added, a card above the list offers a shortcut, then Start with Windows, each skippable.

### Changed

- **Escape** clears the search, then the selection, then hides the window to the tray. Menus and dialogs still take it first, and a terminal keeps it for its script.

## 0.0.8 · 2026-12-07

### Added

- **Registry files (`.reg`)**: listed and described from their leading `;` lines, with a status on each row and in the details (Applied, Not Applied, Partly Applied, or Nothing to Apply for a file of comments). Their Run reads Apply and imports them with `reg import`.
- **Snapshots and Undo**: each apply records what it is about to change, then a toast offers Undo for ten seconds, and Undo Last Apply stays in the details. Undo restores old values, deletes new ones, restores deleted keys whole and deletes keys the apply created; when something changed since the apply, a dialog lists it first, with Undo Anyway.
- **Elevated runs**: Run Mode → Elevated runs an entry as an administrator, through `sudo` in its own tab when `sudo` is set to Inline, else in an administrator's window with a toast saying its output isn't kept. A registry file that writes outside `HKEY_CURRENT_USER` is Elevated by default. A declined prompt shows as Cancelled in the history.

### Changed

- The history records each run's mode, and Elevated runs as such.

## 0.0.7 · 2026-12-06

### Changed

- **Hand checks moved to Koma**: the checklist in TESTING.md is now Koma checks, and the ones still waiting are linked to tasks in Review. TESTING.md is gone.

## 0.0.6 · 2026-11-30

### Added

- **Six more script types**: VBScript (`.vbs`), AutoHotkey (`.ahk`), Bash (`.sh`, with Git Bash), Python (`.py`, with `py`), Cargo (`Cargo.toml`: build, check, test, clippy, fmt, and run for a program) and .NET (a solution's build and test, a program's run). Each is described from its own header, or with stock descriptions for Cargo and .NET tasks.
- **Detached runs**: Run Mode → Detached starts an entry with no window and no tab, outliving the app; a toast says it started, and its row shows Started. VBScript and AutoHotkey run Detached by default; AutoHotkey scripts open through their file association, so the right AutoHotkey version runs them.
- **Settings → Sources**: one checkbox per type, with how many entries it has. A type that is off is never searched for or read; Bash, Python, Cargo and .NET start off.
- **Interpreter for Python**: `py` unless set, such as `python` or a virtual environment's `python.exe`.
- **Missing programs**: a run whose program isn't installed (PowerShell 7, Python, Git Bash, Rust, the .NET SDK, Node.js, AutoHotkey) fails with a message saying what to install.

### Changed

- **Wrappers fold into their script**: a batch file that only starts the PowerShell script beside it (`Restart Explorer.bat`) leaves the list when that script is listed. One that passes arguments of its own stays.
- **A crate inside a workspace** gives no entries of its own: the workspace lists its commands once.
- Every file is read once more on the first start of this version, for what the new scan reads.

## 0.0.5 · 2026-11-30

### Added

- **Root config (`.tcc.toml`)**: each root keeps its entries' settings in a `.tcc.toml` at its top, or in the app's data with Keep Config in the App. The app writes only the key that changed and keeps comments and order; a hand edit shows in the list within a second; a file that doesn't parse is never overwritten, and a notice above the list says where it breaks.
- **Favorites**: a star on each row (in the signature blue when on) and in the right-click menu; the sidebar's Favorites lists them, with their count.
- **Entry settings** in the details panel, saved as they change: Display Name, Description, Working Folder, Interpreter (PowerShell, `pwsh` unless set), Run Mode (Terminal; Detached and Elevated come later), Confirm Before Running and Hidden.
- **Confirm Before Running**: on by default for names with deploy, publish, release, delete, remove or uninstall. Run then turns into a red Confirm that reverts on a click elsewhere, and Enter needs a second Enter.
- **Hiding**: Hide in the right-click menu; Show Hidden in the toolbar shows hidden entries dimmed, with Show Again.
- **Argument presets**: a menu beside the Arguments field fills it from a preset, saves the field as one (Save as Preset…) or removes one.
- **Custom commands**: New Command…, in a root's, category's or project's right-click menu in the sidebar, saves a PowerShell command with its folder and description; it shows and runs as an entry, with Edit Command… and Remove Command.
- **Watching**: a new, changed or deleted script shows without a rescan; build and dependency folders are ignored.
- **Settings → Roots**: Ignore Globs (one per line), Keep Config in the App (asks which to keep when both places have one), and Settings Without an Entry, with Relink to a moved or renamed script, and Remove.

## 0.0.4 · 2026-11-25

### Added

- **Running entries from the list**: a Run button on each row, Enter on the selected row (a search selects its top hit) and a double-click run the entry in a new tab named after it. Running an entry that's already running shows its tab; Run Another starts a second copy. PowerShell scripts run with `pwsh`, batch files with `cmd` from their own folder, npm scripts with `npm run`.
- **History**: every run of an entry is recorded. Rows show how the last run went and when, the sidebar's Running and Recent fill in, and the list sorts by Recent (the default), Most Used or Name.
- **Details** under the list for the selected entry: the full description, the path and command line, an Arguments field that starts from the last run's arguments, Open in Editor, Reveal in Folder, Copy Command, and the last five runs.
- **A right-click menu** on rows: Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path.
- **The arrow keys** move the selection from the search field or the list; Escape clears the search, then the selection.

### Known Limits

- A batch file whose own name holds `%` or `^` (or `&`, `(`, `)`, `,`, `;`, `=` without a space) is refused with a message: `cmd` would misread it. Any folder name works.

## 0.0.3 · 2026-11-25

### Added

- **Roots and the entry list**: Add Folder… adds a folder whose PowerShell, batch and npm scripts then show in a list, each with its type's icon, its project and folders, its name, and the first sentence of what its header says it does. Dependency and build folders are never searched; nested folders are refused.
- **A sidebar** with All Entries, Favorites, Running and Recent (empty for now), then each root's categories and projects to narrow the list to.
- **Search** across every root by name, folders, description and path, best matches first, and **type filters**.
- **Settings → Roots**: a root's name, Enabled, Project Depth and Remove.
- **A cache of what each script said**: later starts read only the files that changed, and Scan Folders Again rescans on demand.

### Fixed

- The runs' manager was created twice at startup; the second copy was thrown away.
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
