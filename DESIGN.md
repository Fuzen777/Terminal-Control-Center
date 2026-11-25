---
type: Agent Instructions
---
# Terminal Control Center Design Reference

> [!abstract]
> This app's declarations and surfaces. Everything else follows the workspace's shared `DESIGN.md` (`C:\Users\Fuzen\Coding\DESIGN.md`); where the two differ, this file wins.

## Declarations

| Declaration | Choice |
| --- | --- |
| Signature color | Blue: Fill `#155dfc`, Text `#51a2ff`. Settings → Appearance → Accent Color as in Tsundoku, with Blue as the default (M8) |
| Density | Compact |
| Icon set | lucide |
| Touch support | No |
| Themes | Dark and light, following Windows by default, as in Tsundoku: the tokens carry both |
| Deviations | Tsundoku's Windows 11 layout (Mica, title bar drawn by the app), with its translucent layers rather than the shared neutral ladder. The terminal's ANSI colors are the script's own output, not design tokens; it has one palette per theme |

---

## Color

Every color is a token in the `@theme` block of `terminal-control-center/src/index.css`, written `light-dark(light, dark)`. Tailwind turns each one into utilities (`bg-surface`, `text-fg-muted`, `border-line`…). Never write a raw color in a component.

Which side of `light-dark()` shows follows `data-theme` on `:root`: `light` or `dark` picks one, and without it both stay, following Windows. Never use `prefers-color-scheme` or Tailwind's `dark:` variant; a color that differs between themes is a token.

> [!info]
> With Mica, the window itself is the background: surfaces are translucent so it shows through. `<html data-backdrop="mica">` makes the page transparent; `solid` (Windows 10) paints `--color-bg` instead.

### Role Mapping

| Role | Token | Usage |
| --- | --- | --- |
| Page | `--color-bg` | Painted only without Mica (Windows 10) |
| Content layer | `--color-surface` | The content area, panels: sunk below the window in both themes |
| Surface | `--color-card` | Cards, one step above the content area |
| Control | `--color-input`, `--color-input-hover` | Inputs, secondary buttons, hovered and selected rows |
| Border | `--color-line`, `--color-line-strong` | Dividers and outlines; strong for emphasis |
| Text Primary, Secondary, Muted | `--color-fg`, `--color-fg-secondary`, `--color-fg-muted` | Primary text; supporting details; labels, empty states and placeholders |
| Signature Text | `--color-accent`, `--color-accent-hover` | `light-dark(#1447e6, #51a2ff)`: focus outlines, the current navigation item's pill, links, the favorite star |
| Signature Fill | `--color-accent-fill`, `--color-accent-fill-hover`, `--color-on-accent` | `#155dfc`, under white text: primary buttons, the selected segment, count badges |
| Error | `--color-danger`, `--color-danger-fill`, `--color-danger-fill-hover`, `--color-on-danger` | Errors, a failed run, destructive actions |
| Close | `--color-close`, `--color-close-pressed`, `--color-on-close` | The title bar's Close under the pointer: Windows' own red |
| Warning | `--color-warning` | Warnings that don't block |
| Success | `--color-success` | A run that succeeded, always with an icon |

> [!tip]
> When one color would serve two distinct roles, add a token rather than sharing one.

---

## Layout

- The window has no frame of its own: the UI draws the title bar, 56 px high. The app's name sits at the top left over the sidebar; Minimize, Maximize and Close sit at the top right, with Windows' own glyphs. The title bar's empty space moves the window.
- The sidebar is a 240 px column under the app's name: Library (All Entries with its count, Favorites, Running, Recent), then Folders, each enabled root with its categories and projects, 16 px further in a level. A root always shows its first level; a category opens when it or something in it is the current place. Settings sits at the column's foot, outside the scrolling part.
- The content layer fills the rest, under the title bar: `--color-surface` with a Border along its top and left and a rounded top-left corner, as in Windows' own Settings app. The entry list or Settings goes there, the terminal panel along its bottom, and the details panel (`DetailsDock`) along its bottom edge.

## Entry List

- A `Page` titled with the place (`Apps › Tsundoku`), or Search Results while a search is typed. On the title's right: the search field (240 px, 28 px high, a search icon inside), the type filters (one `ToggleGroup`, shown when the list has more than one type) and Scan Folders Again (a `ghost` icon button, loading while it scans), then, set apart as the view's controls, the sort (a `SegmentedControl`: Recent, Most Used, Name).
- A row: the type's lucide icon in Text Muted (16 px), then two lines cut short with an ellipsis: where it sits in Text Secondary and its name in Text Primary (14 px), then the summary in Text Muted (12 px, kept when empty so rows keep one height). At its right: the last run (its state icon, as a tab's, then "3 min ago" in 12 px Text Muted, tabular figures) and Run (a `ghost` icon button, `Play`, or `PanelBottom` labeled Show Run while the entry runs).
- The list is a `listbox`: a hovered row takes the Control fill, the selected one `--color-input-hover`. A click selects, a double-click runs; the right-click menu (`ContextMenu`) lists Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path with lucide icons (`Play`, `CopyPlus`, `FilePen`, `FolderOpen`, `ClipboardCopy`, `Copy`).
- The details panel (`DetailsDock`) holds the selected entry: its name line (14 px semibold) and full description (12 px Text Secondary, line breaks kept) with Run (`primary`, `sm`) on the right; an error as a `danger` `StatusMessage`; Path and Command Line as a two-column list in 12 px monospace, selectable; the Arguments `Field` (monospace, 28 px high) beside Open in Editor, Reveal in Folder and Copy Command (`secondary`, `sm`, text since no icon says them plainly); then Last Runs, one line each: state icon, when, duration, arguments.
- Copy Command and Copy Path confirm with the toast (`ToastRegion`), centered at the bottom of the list's area.
- Empty states: no root (Add Folder…, the view's one `primary`), a scan in progress, a place with no entry, Favorites (until M4), Nothing Running, No Recent Runs, and No Matches with Clear Filters.

## Settings

- A `Page` with sections, at most 768 px wide. Roots: Add Folder… (`primary`) on the section's right, then a `Card` per root: its name in a text field saved when left (Enter saves, Escape reverts), its path in monospace Text Muted, then Enabled, Project Depth (a segmented control, 0 to 4) and Remove (`ConfirmButton`: a `secondary` Remove, then a `danger` Confirm that reverts when focus leaves).

## App Icon

A placeholder until Fuzen provides one: a `>_` prompt in the signature blue on a dark rounded square (`src-tauri/icons/source.svg`, rendered to 1024 px, then `npm run tauri icon`).

## Terminal Panel

- Along the bottom of the content layer, under a Border, shown once there is a run. Its top edge drags to resize it (120 px at least, leaving 120 px above); its state is kept in `localStorage`.
- A 40 px bar: the run tabs on the left, then the shown run's actions (Stop while it runs; Rerun and Close once it ended), Collapse or Expand, and Maximize or Restore (`aria-pressed`). All are `ghost` icon buttons.
- A tab is the run's state icon (a spinning loader; a green check; a red cross, with its exit code in the hover text; a muted stop sign), its title in 12 px (monospace for a command line typed in development, since it's code), and its duration in tabular figures. The selected tab takes the Control fill and Text Primary, as hovered tabs do.
- The terminal is Cascadia Mono 13 px over a transparent background, so the content layer shows through. Its palette is One Half Dark or One Half Light (`src/terminalTheme.ts`), the programs' colors rather than the app's.
