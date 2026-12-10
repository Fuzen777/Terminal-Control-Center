# Changelog

All notable changes to Terminal Control Center. Versions follow [Semantic Versioning](https://semver.org/): every change bumps the patch number, and a release bumps the minor or major number, folding in the patch entries since the previous release.

## 0.1.3 · 2026-12-10

### Fixed

- **Fresh Embedded App Icon on Rebuilds**: Watched the generated icon files explicitly in `terminal-control-center/src-tauri/build.rs` so Cargo always recompiles the Windows resource icon when icons change without a version or config edit.

## 0.1.2 · 2026-12-09

### Changed

- **Finalized App Icon** (APPS-001, APPS-002): Kept the `>_` prompt in Signature Blue (`#51a2ff`) on the shared dark rounded tile (`#111111` fill, `#404040` border).

## 0.1.1 · 2026-12-08

### Added

- **Project Depth All** (TCC-001): Settings → Roots → Project Depth has All after 0 to 4, making every folder down to a script's a level of its project, so the sidebar shows the whole tree. A last `Scripts` folder and a folder repeating the one above it are still left out.
- **Guide lines in the sidebar** (TCC-007): a dotted line down each nesting level of the folder tree, so what sits under what reads at a glance.
- **Settings → About** (TCC-010): the version and the data folder, with Open Data Folder.
- **Theme button** (TCC-012): in the title bar, before Minimize. A click switches between light and dark, a right-click goes back to Auto.

### Changed

- **Settings is centered** (TCC-011) in the window, at most 768 px wide, its title above the column.

### Fixed

- With the details open and the terminal panel open in a short window, the list's title and toolbar no longer draw over the terminal panel: the panel gives way down to 120 px and the list keeps at least 120 px.
- The details' Command Line follows a changed Working Folder or Interpreter at once, instead of when the entry is selected again.

## 0.1.0 · 2026-12-08

The first release: everything in v1's plan, from 0.0.1 to 0.0.9, folded into one entry.

### Added

- **A Windows 11 window**: Mica, its own title bar (Minimize, Maximize with Snap Layouts, Close), its size and position kept between starts, and one copy at a time (a second start brings the running window to the front).
- **The tray**: Close hides the window and the app keeps running. The tray's tooltip counts the runs in progress, its menu lists them (picking one shows its tab), and Quit asks first while runs are in progress, naming them.
- **Global shortcut**: Settings → Background takes any chord pressed in its field. It brings the window up from any app with the search focused, and pressed again hides it. Ctrl+Alt chords (AltGr on this layout) and chords another app holds are refused.
- **Start with Windows**: the installed app can start at sign-in, waiting in the tray.
- **Notifications**: a run that ends while the window is away says how it went and how long it took. A run you stopped stays quiet.
- **First steps**: once a folder is added, a card offers the shortcut, then Start with Windows, each skippable.
- **Roots and the entry list**: Add Folder… adds a folder whose scripts and tasks then show, each with its type's icon, where it sits, its name, and the first sentence of what its own header says it does. Dependency and build folders are never searched; nested roots are refused.
- **Ten script types**: PowerShell, batch, registry files, VBScript, AutoHotkey and npm from the start; Bash (Git Bash), Python, Cargo and .NET once switched on in Settings → Sources. A batch file that only starts the PowerShell script beside it folds into that script, and a crate inside a workspace gives no entries of its own.
- **Browsing**: the sidebar's All Entries, Favorites, Running and Recent, then each root's categories and projects. Search across every root by name, folders, description and path, best matches first; type filters; sorting by Recent, Most Used or Name.
- **Fast starts and live updates**: a cache of what each script said, so later starts read only what changed, and a watcher that shows an added, changed or deleted script within a second.
- **Terminals in the window**: each run is a tab in a panel along the bottom, with colors, typing, copy and paste, and resizing. Its state (an icon) and duration show on its tab. Stop ends the run and everything it started; Rerun starts it again in its tab; Close removes a finished one. The panel resizes, collapses to its tabs or fills the content area, and stays that way. Output is kept while the window is hidden.
- **Running entries**: a row's Run, Enter or a double-click runs an entry in a tab named after it, or shows its run in progress; Run Another starts a second copy. Each type runs with its own program, found on a PATH read fresh, and a missing one is named with what to install.
- **Details** for the selected entry: the full description, the path and command line, an Arguments field that starts from the last run's arguments, Open in Editor (never runs the script), Reveal in Folder, Copy Command, and the last five runs.
- **History**: every run is kept, so the last run on each row, Recent and Most Used survive restarts.
- **Root config (`.tcc.toml`)**: each root's entries' settings live in a `.tcc.toml` at its top, or in the app's data. The app writes only the key that changed and keeps comments and order; a hand edit shows within a second; a file that doesn't parse is never overwritten.
- **Entry settings**: Display Name, Description, Working Folder, Interpreter, Run Mode, Confirm Before Running (on by default for deploy, publish, release, delete, remove or uninstall) and Hidden; Favorites; argument presets; custom PowerShell commands made from the sidebar's right-click menu; settings left without an entry, with Relink.
- **Detached runs**: no window and no tab, outliving the app. VBScript and AutoHotkey run Detached by default.
- **Elevated runs**: as an administrator, through `sudo` in the run's own tab when `sudo` is set to Inline, else in an administrator's window.
- **Registry files**: a status on each row (Applied, Not Applied, Partly Applied, Nothing to Apply), Apply through `reg import` with a snapshot first, and Undo from a toast or Undo Last Apply, listing first what changed since the apply.
- **Appearance**: Settings → Appearance picks the theme (Auto, Light or Dark) and the accent color (Blue, Indigo, Teal, Green, Amber, Rose, Purple, or any color from Windows' color picker). The window, its title bar and Mica, and every open terminal follow at once.
- **Keyboard**: typing in the list or the sidebar goes to the search; Ctrl+F focuses the search; the arrows and Enter move the selection and run; Ctrl+Tab and Ctrl+Shift+Tab go through the run tabs; Ctrl+Shift+J collapses or expands the terminal panel; in a terminal, Ctrl+Shift+F finds in its output and Ctrl+Shift+W closes a finished run. Every other key in a terminal, Ctrl+C, Ctrl+R, Ctrl+L and Ctrl+D included, reaches the script. Escape clears the search, then the selection, then hides the window.
- **Tooltips**: every hover text is the app's own, showing a control's shortcut as key caps, and a cut-off name, path or title in full only while it is cut off.
- **Install and uninstall**: `Scripts\Terminal Control Center - Build-Portable.cmd` builds the app, swaps it into `D:\Apps\Fuzen\Terminal Control Center`, starts it and adds a Start menu shortcut. `Scripts\Uninstall.cmd` removes the shortcut, the startup entry and the install folder, keeping the data.

### Known Limits

- Capital letters typed with Shift don't answer `choice` (lowercase does). Tracked in TODO, for 0.1.1.
- A batch file whose own name holds `%` or `^` (or `&`, `(`, `)`, `,`, `;`, `=` without a space) is refused with a message: `cmd` would misread it. Any folder name works.
- The icon is still the placeholder: a `>_` prompt in blue on a dark square.
