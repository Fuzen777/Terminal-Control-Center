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

### Registry

- [ ] Registry Changes view: every value changed through the app, with its original, applied and current data, and Revert. It builds on v1's snapshots (taken before each import, used by Undo) and on each `.reg` entry's live status.

---

## Features in Consideration

### Elevation

- [ ] Elevated helper: the app's own exe, started elevated through UAC, hosts the pseudo-console of elevated runs and relays it to the app over a named pipe. Elevated output then stays in the app whether or not Windows' `sudo` is enabled, and the external-window fallback goes away. v1 uses `sudo` in inline mode, with an external elevated window as its fallback; the goal is no external window at all.

### Resources

- [ ] Unload the WebView after some idle minutes with no run in progress, and recreate it on the hotkey, so the resident app holds little memory.
