---
type: TODO
rules:
  top-level-categories:
    - Quick Wins
    - Features
    - Concerns
    - Fixes
    - Testing
    - Features in Consideration
  sub-categories: Group tasks by the feature or part of the app they touch. When a task needs another one, the prerequisite comes first.
  quick-wins: Simple, uncontentious tasks that fit in one pass. This category takes precedence over the others, except Concerns and Features in Consideration, which need their category for context. Its only sub-categories are Features and Fixes, and entries about neighbouring components sit next to each other.
---
# Terminal Control Center TODO

> [!info]
> v1 itself is specified in [PROJECT](./PROJECT.md), and built following the [Implementation Plan](<./DOCUMENTATION/Specs/Implementation Plan.md>). This list holds what comes after it.

## Features

### Runs

- [ ] Argument forms generated from a script's `param()` block and its `.PARAMETER` help, in place of the free-text arguments field.
- [ ] Sequences: several entries run in order (Check → Build → Deploy), stopping at the first failure.
- [ ] Dev-server awareness: Restart, and the detected localhost address shown as a link.
- [ ] Drop a file or folder on an entry to pass it as its argument (`extract-archives.cmd`).
- [ ] Saved output for past runs, with search.

### Index

- [ ] Missing-interpreter warnings (AutoHotkey, Git Bash, `py` or `python`).
- [ ] Python scripts run with their project's virtual environment (`.venv\Scripts\python.exe`) when it has one, without setting Interpreter by hand.

### Registry

- [ ] Registry Changes view: every value changed through the app, with its original, applied and current data, and Revert. It builds on v1's snapshots (taken before each import, used by Undo) and on each `.reg` entry's live status.

---

## Fixes

### Terminal

- [ ] **High priority once v1 runs.** Capital letters typed with Shift don't answer `choice` (`choice /c YN` ignores Shift+N; lowercase works, so `Apps › Poids Vesta Venus › Deploy` takes `y` but not `Y`). The pseudo-console turns xterm.js's plain text back into key presses and adds a Shift press of its own, which `choice` takes badly. The fix is Windows Terminal's: send every key press and release as a win32-input-mode sequence (`ESC [ Vk ; Sc ; Uc ; Kd ; Cs ; Rc _`), leaving to xterm.js only copy, paste, IME composition and dead keys (BÉPO's). Found in M1 (2026-11-25):
  - Sending `ESC[78;49;78;1;16;1_` by hand answers `choice`.
  - Encoding only printable characters that way breaks Escape (a lone `ESC` then runs into the next sequence), so it has to be every key or none.
  - Creating the pseudo-console without `PSEUDOCONSOLE_WIN32_INPUT_MODE` doesn't help.

---

## Features in Consideration

### Elevation

- [ ] Elevated helper: the app's own exe, started elevated through UAC, hosts the pseudo-console of elevated runs and relays it to the app over a named pipe. Elevated output then stays in the app whether or not Windows' `sudo` is enabled, and the external-window fallback goes away. v1 uses `sudo` in inline mode, with an external elevated window as its fallback; the goal is no external window at all.

### Resources

- [ ] Unload the WebView after some idle minutes with no run in progress, and recreate it on the hotkey, so the resident app holds little memory.

### Entries

- [ ] Open in Editor in an editor of Fuzen's choosing (VS Code, Zed) rather than the file type's Edit action, which opens a `.ps1` in the legacy PowerShell ISE and a batch file in Notepad.
