---
type: Testing
---
# Testing

What to check by hand in the real app. Every change here passed `Scripts\Check.cmd`. Tick a box once it works; when something is off, tell Claude in the Terminal Control Center project with the item's number and what you saw.

Up to date with 0.0.6 (2026-11-30).

## Before You Start

1. Run `Scripts\Dev.cmd` for a development build (its own data folder, beside any installed copy), or `Scripts\Build.cmd` for the release exe in `D:\Dev\terminal-control-center\target\release\TerminalControlCenter.exe`.

## Window

**1. Title bar** · 0.0.1 · Claude tried in the development build without the real pointer: Mica shows, the window over Maximize answers Windows as a maximize button, and Minimize, Maximize, Restore Down and Close work. The Snap Layouts flyout itself only shows for a real pointer
- [ ] The window opens with Mica behind the sidebar and title bar, without a white flash.
- [ ] Rest the pointer on Maximize → Windows 11's Snap Layouts open under it; picking a layout snaps the window there. Minimize and Maximize turn gray under the pointer; Close turns red.
- [ ] Drag the window by the title bar's empty space or the app's name → it moves; double-click there → it maximizes and restores.
- [ ] Resize from each edge and corner, the top one included.

**2. Tray** · 0.0.1 · Claude tried, through the tray icon's messages: Close hides, a left click and Show bring the window back in front, Quit exits
- [ ] Close hides the window; the tray icon shows "Terminal Control Center" on hover.
- [ ] A left click on the tray icon, or Show in its right-click menu, brings the window back in front.
- [ ] Quit in the tray's menu exits: the icon goes and no `TerminalControlCenter.exe` (or `terminal-control-center.exe` in development) is left in Task Manager.

**3. One copy and window state** · 0.0.1 · Claude tried: a second launch shows the hidden window, with one window; the release exe kept its size and position across a Quit and a restart
- [ ] Starting the app again while it runs (hidden or not) brings the running window to the front, with no second tray icon.
- [ ] Move and resize the window, quit from the tray, start again → it opens where and as large as it was; maximized, it opens maximized.

## Runs

In a development build, type a command line in the field above the terminal panel and press Enter.

**4. Terminal** · 0.0.2 · Claude tried by script: `pwsh -NoProfile` gives a prompt, red text is red, Up recalls the last command, Ctrl+C interrupts `ping -t`, `choice /c YN` takes a lowercase answer, dragging the panel reflows the program
- [ ] `pwsh -NoProfile` → a prompt; type and run a few commands, use the arrow keys and history.
- [ ] Select text with the mouse, Ctrl+C → it's copied; Ctrl+C with nothing selected interrupts `ping -t 127.0.0.1`. Ctrl+V pastes.
- [ ] `choice /c YN` → `y` answers it. (A capital `Y` typed with Shift doesn't yet: a known limit.)
- [ ] Drag the panel's top edge, collapse it, maximize it, restart the app → it comes back as you left it.
- [ ] The terminal follows the light or dark theme and lets the window's background show through.

**5. Stop, Rerun, Close** · 0.0.2 · Claude tried by script: Stop ended a `ping -t` nested under pwsh and cmd with no `ping.exe` left, Rerun restarted it in the same tab, Close removed the tab
- [ ] Run `ping -t 127.0.0.1`, Stop → the tab shows Stopped at once and Task Manager has no `PING.EXE`.
- [ ] Rerun → it starts again in the same tab from a clean screen. Close on a finished tab removes it.
- [ ] Two runs at once (`ping -n 10 127.0.0.1` twice) → each tab keeps its own output and state.

**6. Hidden window and quitting** · 0.0.2 · Claude tried by script: all 20 replies of `ping -n 20` showed once after hiding and showing the window; forcing the app's process to end during a run left no process (Quit from the tray not tried)
- [ ] Run `ping -n 20 127.0.0.1`, close the window to the tray, bring it back after a few seconds → every reply is there, in order, once.
- [ ] Run `ping -t 127.0.0.1`, Quit from the tray → no `PING.EXE` or `cmd.exe` of it is left.

**7. sudo** · 0.0.2 · Claude tried with Fuzen approving the prompts: the elevated `whoami` printed High Mandatory Level in the tab; Stop ended an elevated `ping -t`
- [ ] `sudo cmd /c "whoami /groups | findstr High"` → Windows asks; after approving, `High Mandatory Level` shows in the tab.

## Entries

**8. Adding a folder** · 0.0.3 · Claude tried by script, adding through the app's command rather than the folder dialog: `C:\Users\Fuzen\Coding` listed 196 entries in 0.4 s, none from `node_modules` or `Quartz\.vscode-test`; `Coding\Apps` and `C:\Users\Fuzen` were refused as nested
- [ ] On a fresh development build, Add Folder… in the empty list → Windows' folder dialog; pick `C:\Users\Fuzen\Coding` → the entries show within a second.
- [ ] Settings → Roots → Add Folder…, pick `C:\Users\Fuzen\Coding\Apps` → a message says it's inside Coding, which is already added.
- [ ] The many `Build.ps1` rows each show their mod's folders (`Game Mods › Enshrouded › My Mods › Grimoire › Build`).
- [ ] Hover a row's summary → the whole description shows.

**9. Browsing and search** · 0.0.3 · Claude tried by script: picking Apps then Tsundoku narrowed the list to its 14 entries; `tsun check` listed `Apps › Tsundoku › Check` first, with the first sentence of its `rem` header; clearing the search brought all 196 back
- [ ] Pick a category, then a project, in the sidebar → the list narrows, and the title says where it is.
- [ ] Type `tsun check` → `Apps › Tsundoku › Check` comes first. Escape clears the search and brings the place's list back.
- [ ] Turn a type's toggle off → its rows go; restart → it's still off.

**10. Roots in Settings and later starts** · 0.0.3 · Claude tried by script: Remove turned into Confirm and back on a click elsewhere; a second start read none of the 117 unchanged files (development log: `0 parsed`)
- [ ] Rename a root, then empty its name → it goes back to the folder's name. Uncheck Enabled → its entries leave the list; check it → they come back.
- [ ] Set Project Depth to 1 → the sidebar lists Apps, Game Mods… with nothing under them; back to 2 → their projects come back.
- [ ] Remove, then Confirm → the root and its entries go. Remove, then click elsewhere → nothing happens.
- [ ] Edit a script's header, press Scan Folders Again → the row shows the new summary.

## Running Entries

**11. Running from the list** · 0.0.4 · Claude tried by script in the development build: Enter on `tsun check` opened a tab titled `Apps › Tsundoku › Check`, which then Succeeded and its row showed a check and "3 min ago"; Enter again while it ran showed the same tab; Run Another opened a second one; npm `Poids Vesta Venus › dev` ran Vite until Stop, after which no `node.exe` of it was left
- [ ] Type `tsun check`, press Enter → a tab titled `Apps › Tsundoku › Check` runs it; once done, the row shows a check (or a cross) and when it ran.
- [ ] Press Enter again while it runs → the same tab comes forward. Right-click the row → Run Another opens a second tab.
- [ ] Double-click a row → it runs. Click its Run button → it runs; while it runs, the button reads Show Run.
- [ ] Arrow keys from the search field move the selection; Escape clears the search, then the selection.

**12. A script that asks** · 0.0.4 · not tried by Claude: its permissions don't allow starting a production deploy, even to answer no
- [ ] Run `Apps › Poids Vesta Venus › Deploy` → `Deploy to production [Y,N]?` shows in its tab; type `n` → `Deploy cancelled.`, then any key ends it.

**13. History and sorts** · 0.0.4 · Claude tried by script: after a few runs, Recent put the latest first and Most Used the most-run first; both orders and the chosen sort held across a restart of the app; Running listed the one entry in progress, with its count
- [ ] Run two entries a few times each → Recent and Most Used order them as expected; Running lists what is running, Recent the last ones run.
- [ ] Quit and start again → the same order, the same sort chosen, the rows' last runs still shown.

**14. Details and the menu** · 0.0.4 · Claude tried by script: Open in Editor opened `Check.cmd` in Notepad and `Prune-Build.ps1` in PowerShell ISE, and ran nothing; Reveal in Folder and Copy Path not tried
- [ ] Select a row → the details show its description, path, command line and last runs. Type arguments → the command line follows; Run uses them, and next time the field starts from them.
- [ ] Open in Editor on a `.cmd`, a `.ps1` and a `package.json` script → each opens in an editor, and no tab or window runs it.
- [ ] Reveal in Folder → Directory Opus (or File Explorer) shows the file selected. Copy Command and Copy Path → a toast says so, and the clipboard holds them.

## Root Config

**15. Favorites, settings and hand edits** · 0.0.5 · Claude tried by script in the development build: the star on Check wrote only its two lines to a new `C:\Users\Fuzen\Coding\.tcc.toml`, which `git status` showed as the one new file; a hand-written `name` showed in the row in 0.7 s; a comment written by hand survived the app's next write. The probe file was deleted afterwards
- [ ] Star an entry → the star turns blue, Favorites lists it, and `.tcc.toml` gains its lines. Star it off → they go (and the file, if nothing else is in it).
- [ ] In the details, change Display Name, Description and Working Folder, then press Enter → the row and the command line follow, and the file has each key. Clear them → the keys go.
- [ ] Add a comment to `.tcc.toml` by hand, then change a setting in the app → the comment is still there.
- [ ] Break the file (`favorite = `) → a notice above the list names the file and line, the list keeps its settings, and a change in the app says the file doesn't parse. Fix it → the notice goes.

**16. Confirm, hiding and presets** · 0.0.5 · Claude tried by script: the 10 deploy, publish and release entries all ask; `confirm = false` on one stopped it asking; a row's Run turned into Confirm and back on a click elsewhere. Confirm itself was never pressed, and the Enter path, Hide and presets weren't tried
- [ ] Select an entry that asks (a `publish`) and press Enter → "Press Enter again to run it." shows; a second Enter runs it. Pick another row in between → it asks again.
- [ ] Hide an entry from its right-click menu → it leaves the list and the counts. Show Hidden → it shows dimmed; Show Again restores it.
- [ ] Type arguments, Save as Preset…, name it → the bookmark menu lists it; clear the field and pick it → the field fills. Remove it → it goes from the menu and the file.

**17. Custom commands** · 0.0.5 · Claude tried by script: a command saved in Coding with `git status --short` in `.` ran in a tab and Succeeded, then was removed. Pull Workspace with `git pull` wasn't run, so the workspace wasn't changed
- [ ] Right-click Coding in the sidebar → New Command… → Pull Workspace, `git pull`, folder empty → it shows in the list; Run opens a tab that pulls.
- [ ] Right-click a project → New Command… → its folder is filled in, and the command shows under that project. Edit Command… renames it; Remove Command removes it.

**18. Watching and orphans** · 0.0.5 · Claude tried by script: a new `.cmd` in this project's `tests` showed in 0.7 s; starred then renamed, it was listed under Settings Without an Entry with its new name as a candidate, and Relink gave it its star back. The probe was deleted afterwards
- [ ] Create a `.cmd` in a project folder → it shows without Scan Folders Again. Delete it → it goes.
- [ ] Rename a script that has a setting → Settings → Roots lists its old path under Settings Without an Entry; Relink → pick the new name → its settings are back. Remove on another one deletes its settings.
- [ ] Add `**/gradlew.bat` to Ignore Globs and leave the field → those entries go. Clear it → they come back.
- [ ] Tick Keep Config in the App → `.tcc.toml` moves to the app's data (`%LocalAppData%\io.github.fuzen777.terminal-control-center.dev\roots`) and the settings stay. Put a `.tcc.toml` back in the folder by hand, then untick → a dialog asks which to keep.

## Script Types and Detached Runs

**19. Sources** · 0.0.6 · Claude tried by script in the development build: switching on Bash, Python, Cargo and .NET listed 300 Bash, 245 Python, 36 Cargo and 60 .NET entries beside the others; switching Python off again left it unwalked (the scan's file count dropped and parsed nothing)
- [ ] Settings → Sources → tick Python → its scripts appear in the list within a few seconds, and the row says how many. Untick it → they go, and the row says Off.
- [ ] The type filters above the list offer only the types that are on and have entries.

**20. Folding and workspaces** · 0.0.6 · Claude tried by script: `PowerShell › Restart Explorer` showed once, from its `.ps1`; `start-app-visible.cmd` stayed; Cargo listed Tsundoku's workspace once and only the top workspaces under `Game Mods`
- [ ] Search `restart explorer` → one entry, described by its `.ps1`.
- [ ] With Cargo on, `Apps › Tsundoku` shows `build`, `check`, `test`, `clippy`, `fmt` once, and no entries for `core` or `src-tauri`.

**21. Detached runs** · 0.0.6 · Claude tried by script: Kotodama's `start-tray.vbs` started its `tray.ps1` with no tab, recorded as Started; `AutoHotkey.ahk` showed the toast "Started AutoHotkey › AutoHotkey" and opened through AutoHotkey's launcher, which then waited on a dialog of its own (the script has no `#Requires` and uses v1 syntax), so its reload wasn't seen
- [ ] Run `Apps › Kotodama › start-tray` → a toast says Started, no tab opens, the Kotodama dev tray appears; the row shows Started.
- [ ] Run an `.ahk` that is already running (`AutoHotkey › Typography`) → it reloads. In its details, Run Mode shows Detached with Terminal and Elevated greyed out.
- [ ] Set a `.ps1`'s Run Mode to Detached and run it → no window flashes, no tab opens. Set it back to Terminal → the `mode` line leaves `.tcc.toml`. Set a `.vbs` to Terminal → `mode = "terminal"` is written, and it runs in a tab with `cscript`.

**22. Missing programs and new types' runs** · 0.0.6 · Claude tried by script: `cargo check` on Tsundoku's workspace ran in a tab and Succeeded; a Python entry with the interpreter `no-such-python` failed with the missing-program error. A missing Git Bash was only tried in the unit tests (a faked registry and PATH)
- [ ] With Cargo on, run Tsundoku's `check` → it runs in a tab and succeeds.
- [ ] Set a Python script's Interpreter to `nothing-here` and run it → "Couldn't find nothing-here…" shows and nothing starts. Clear the field → it runs with `py`.
- [ ] With Bash on, run a `.sh` → it runs in a tab with Git Bash.
