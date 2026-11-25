---
type: Testing
---
# Testing

What to check by hand in the real app. Every change here passed `Scripts\Check.cmd`. Tick a box once it works; when something is off, tell Claude in the Terminal Control Center project with the item's number and what you saw.

Up to date with 0.0.1 (2026-11-25).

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
