---
type: Agent Instructions
---
# Shirei Design Reference

> [!abstract]
> This app's declarations and surfaces. Everything else follows the workspace's shared `DESIGN.md` (`C:\Users\Fuzen\Coding\DESIGN.md`); where the two differ, this file wins.

## Declarations

| Declaration | Choice |
| --- | --- |
| Signature color | Blue: Fill `#155dfc`, Text `#51a2ff`, the default of Settings → Appearance → Accent Color, which also offers Tsundoku's Indigo, Teal, Green, Amber, Rose and Purple, and a custom color |
| Density | Compact |
| Icon set | lucide |
| Touch support | No |
| Themes | Dark and light, following Windows by default (Settings → Appearance → Theme), as in Tsundoku: the tokens carry both |
| Deviations | Optional Windows 11 Mica and Windows 10 v1809+ Acrylic backdrops (default Solid), with translucent layers rather than the shared neutral ladder. The terminal's ANSI colors are the script's own output, not design tokens; it has one palette per theme |

---

## Color

Every color is a token in the `@theme` block of `shirei/src/index.css`, written `light-dark(light, dark)`. Tailwind turns each one into utilities (`bg-surface`, `text-fg-muted`, `border-line`…). Never write a raw color in a component.

Which side of `light-dark()` shows follows `data-theme` on `:root`: `light` or `dark` picks one, and without it both stay, following Windows. Never use `prefers-color-scheme` or Tailwind's `dark:` variant; a color that differs between themes is a token.

> [!info]
> With Mica or Acrylic, the window itself is the background: surfaces are translucent so it shows through. `<html data-backdrop="mica">` and `<html data-backdrop="acrylic">` make the page transparent; `solid` (the default, and fallback on unsupported Windows versions) paints `--color-bg` instead. Under `acrylic`, `--color-surface` (`light-dark(rgb(245 245 245 / 0.72), rgb(20 20 20 / 0.72))`) and `--color-card` (`light-dark(rgb(255 255 255 / 0.88), rgb(38 38 38 / 0.78))`) stay firmer so entry text and transparent terminal output stay crisp over bright or busy windows behind the app.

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
| Signature Tint | `--color-accent-tint`, `--color-accent-tint-hover`, `--color-accent-tint-border` | Subtle `color-mix` tint of `--color-accent`: active filter trigger (`Types`), active include filter chips, and active `ToggleButton` (`Show Hidden`) |
| Tooltip | `--color-tooltip`, `--color-on-tooltip`, `--color-on-tooltip-soft`, `--color-tooltip-key` | The tooltip's chip (`#2b2b2b` in light, `#404040` in dark), its text, its later lines, and a shortcut's key caps |
| Error | `--color-danger`, `--color-danger-fill`, `--color-danger-fill-hover`, `--color-on-danger` | Errors, a failed run, destructive actions |
| Warning | `--color-warning` | Warnings that don't block |
| Success | `--color-success` | A run that succeeded, always with an icon |
| Icon Badges | `--color-icon-{blue,teal,green,amber,rose,purple,neutral}` (`-bg`, `-border`) | Seven semantic light/dark badge palettes calibrated to match Shirei's accent hues for custom and smart icons |

> [!tip]
> When one color would serve two distinct roles, add a token rather than sharing one.

### Accents

Each accent is a `[data-accent]` block in `index.css` setting the four Signature tokens, light and dark. `theme.ts` puts `data-accent` on `<html>`; each swatch in the picker carries its own, so it shows its color whichever accent is on. Blue repeats the `@theme` values. Custom derives the four from `--accent-custom` in OKLCH, keeping its hue and some of its chroma at fixed lightnesses, so white text on it reads as on the presets.

---

## Layout

- The window has no frame of its own: the UI draws the shared title bar (workspace DESIGN.md → Title Bar), 56 px high. The app's name sits at the top left over the sidebar; Minimize, Maximize and Close sit at the top right, with Windows' own glyphs; before them, the theme button (`@fuzen/ui`'s, given the size and color of an `IconButton`: `Sun`, `Moon` or `SunMoon` for the theme picked; a click switches light and dark, a right-click sets Auto; its tooltip says both). The title bar's empty space moves the window.
- The sidebar is a 240 px column under the app's name: Library (All Entries with its count, Favorites, Running, Recent), Virtual Folders (a `+` button on the section header to create one, each folder with its visible entry count and right-click Edit…, Rename, Delete), then Folders, each enabled root with its categories and projects, 16 px further in a level, with a dotted `--color-line-strong` guide down each level a row sits in, under where that level's labels start (a root's: its icon's middle). A root always shows its first level; a category opens when it or something in it is the current place. Settings sits at the column's foot, outside the scrolling part.
- The content layer fills the rest, under the title bar: `--color-surface` with a Border along its top and left and a rounded top-left corner, as in Windows' own Settings app. On the left sit the entry list (or Settings) and the terminal panel along its bottom; on the right sits the full-height details inspector (`DetailsDock`), always docked and collapsible on wide windows so selecting entries never shifts the list or terminal vertically.

## Entry List

- A `Page` titled with the place (`Apps › Tsundoku`), or Search Results while a search is typed. On the title's right: the search field (240 px, 28 px high, a search icon inside), the compact **Types** multi-select filter popover button (`Types` + count badge when filtered, right-click to clear, with an `All` row, tri-state type checklist with icons and tabular counts, right-click Solo, and footer summary + Clear) plus inline active filter chips when filtered (subtle accent tint for include, dashed muted border with strikethrough for exclude; right-click flips direction, `×` or middle-click removes), Show Hidden (a `ToggleButton` using the same subtle accent tint when active), and Scan Folders Again (a `ghost` icon button, loading while it scans), then, set apart as the view's controls, the **View** switcher (`SegmentedControl`: `List`, `Cards`, `Tiles` icons, persisted globally in `localStorage`), the sort (`SegmentedControl`: Recent, Most Used, Name), and the Details inspector toggle.
- **List, Cards, and Tiles**: `List` renders compact horizontal rows (28 px resolved icon badge, place + name, 1-line summary, registry badge, last run, favorite star, Run). `Cards` renders an auto-fill grid (`minmax(220px, 1fr)`) with a 40 px icon visual, star and Run actions, optional place breadcrumb (omitted inside a single project), title, 1-line summary, and a footer with script type or registry badge plus last run. `Tiles` renders a dense launcher grid (`minmax(136px, 1fr)`) with a centered 48 px icon visual, 1–2 line centered title, compact status indicator + provider label, top-left favorite star, and top-right hover Run button.
- **Context-Smart Icons & Picker**: Mixed views pair an inherited project/folder logo (custom, Windows `desktop.ini`, or detected project file) with a colored smart-action corner sub-badge; single-project views flip cleanly to the colored smart-action icon with no duplicate project stamp. Sidebar folders, projects, and virtual folders display custom, `desktop.ini`, project logos, and smart keyword icons. `IconPickerModal` provides `Icons` (searchable curated Lucide subset + 7 `--color-icon-*` swatches), `Emoji` (curated grid + custom input + tint swatches), and `Image / App Icon` (`Browse Image…`, `Extract from App / Shortcut…`, and quick-reuse strip of detected/cached logos), plus `Reset to Auto` and the active source label.
- A row: the type's lucide icon in Text Muted (16 px), then two lines cut short with an ellipsis: where it sits in Text Secondary and its name in Text Primary (14 px), then the summary in Text Muted (12 px, kept when empty so rows keep one height). At its right: the last run (its state icon, as a tab's, then "3 min ago" in 12 px Text Muted, tabular figures) and Run (a `ghost` icon button, `Play`, or `PanelBottom` labeled Show Run while the entry runs and the default action is Focus Existing, or for a running registry file).
- The list is a `listbox`: a hovered row takes the Control fill, the selected one `--color-input-hover`. A click selects, a double-click runs; the right-click menu (`ContextMenu`) lists Run, Run Another, Open in Editor, Reveal in Folder, Copy Command, Copy Path with lucide icons (`Play`, `CopyPlus`, `FilePen`, `FolderOpen`, `ClipboardCopy`, `Copy`).
- The details inspector (`DetailsDock`) sits full-height on the right beside both the entry list and the terminal panel (drag-resizable on its left edge between 280 px and 640 px, leaving at least 420 px for the main column; collapsible via its header button or the toolbar toggle next to Sort, both persisted in `localStorage`). On wide windows it stays docked with a quiet empty state when nothing is selected; below 700 px content width it overlays the right edge only while an entry is selected. Inside, a pinned compact header shows the entry title (truncated with tooltip), type badge (plus registry status and a subtle accent-tinted Customized badge when overridden), favorite star toggle, primary Run/Apply (or Confirm/Show Run), and compact quick actions (`Open in Editor`/`Edit Command…`, `Reveal in Folder`, `Copy Command`, `Run Another` for non-registry runnable entries, or `Undo Last Apply`). Below it scrolls one compact column: the description with an anchored left `+`/`-` toggle between summary and full text, a contextual run-mode and execution summary banner (runtime, working folder, mode, confirm/ongoing/snapshot callouts), Arguments with the Presets menu and one-click preset pills (plus interactive PowerShell parameter switches/fields synced bidirectionally with Arguments and the live command line, Batch positional hints, or a capped Registry Changes list in place of Arguments for `.reg` files), Virtual Folders, a compact monospace Command Line with an inline `Show Path`/`Hide Path` toggle, Last Runs (with clickable `Use Args` chips on runs carrying arguments), and collapsible `Settings` and soft-wrapped line-numbered `Source Preview` accordions (both persisted in `localStorage`, defaulting collapsed).
- Copy Command and Copy Path confirm with the toast (`ToastRegion`), centered at the bottom of the list's area.
- Empty states: no root (Add Folder…, the view's one `primary`), a scan in progress, a place with no entry, No Favorites Yet, Nothing Running, No Recent Runs, and No Matches with Clear Filters.
- The row's star (`Star`, a `ghost` icon button) sits before Run: filled in `--color-accent` (the signature) when on; when off, it shows only while the row is hovered or the star focused.
- An entry that asks first turns its Run (the row's and the details') into a `danger` `sm` Confirm on the first press; a click on anything but a Run or Confirm turns it back. After one Enter, the details say "Press Enter again to run it." in 12 px Text Secondary.
- Hidden entries, shown with Show Hidden (a `ToggleButton` after the type filters, tinted subtly with the active accent when on), are dimmed to 50% (icon and text; the buttons stay). The right-click menu adds Add to Favorites or Remove from Favorites (`Star`, `StarOff`), Hide or Show Again (`EyeOff`, `Eye`); a custom command's has Edit Command… (`Terminal`), Reveal in Folder, Copy Command and Remove Command (`Trash2`, red) instead of the file actions.
- Beside the Arguments field, a `Menu` with `Bookmark` lists the presets (each fills the field), Save as Preset… (a `Modal` asking the name) and Remove for each (red).
- The details' Settings section, after the actions: a two-column grid of 12 px labels in Text Muted and 28 px text fields saved when left (Working Folder and Interpreter in monospace), Run Mode as a `SegmentedControl`, then Confirm Before Running, Ongoing Script and Hidden as checkboxes. A custom command shows only Run Mode and the checkboxes, and Edit Command… replaces Open in Editor.
- A root's config that doesn't parse shows above the list as a warning `StatusMessage`: which root, then the file, line and parser message as its detail.
- The sidebar's roots, categories and projects have a right-click menu with New Command… (`Terminal`), which opens the command `Modal`: Name, Command (monospace), Folder (monospace, the place right-clicked) and Description, then Cancel and Save Command.

## Modals

- `Modal`: a `--color-backdrop` (black at 60%) layer over the window, and a card of `--color-bg` with a strong Border, a 12 px radius and a shadow, at most 512 px wide and 85% of the window high. Its title is 16 px semibold; its actions sit at the bottom right (Cancel `ghost`, then the confirming action). Escape, Cancel and a click on the backdrop close it; its first field gets the focus, which goes back when it closes.

## Settings

- A `Page` with sections, at most 768 px wide and centered in the content layer, its title above the column (`Page`'s `narrow`). Roots: Add Folder… (`primary`) on the section's right, then a `Card` per root: its name in a text field saved when left (Enter saves, Escape reverts), its path in monospace Text Muted, then Enabled, Project Depth (a segmented control, 0 to 4 and All) and Remove (`ConfirmButton`: a `secondary` Remove, then a `danger` Confirm that reverts when focus leaves).
- Under a hairline in each root's card: Ignore Globs (a monospace text area, one glob a line, saved when left, its hint under it), Keep Config in the App (a checkbox; when both places have a config, a `Modal` with Cancel, Keep the App's `secondary` and Keep the Folder's `primary`), then Settings Without an Entry: each key in monospace, a Relink `Menu` of candidates when there are some, and Remove (`ConfirmButton`).

- Sources, under the roots: a hint in 12 px Text Muted, then one `Card` whose rows are split by hairlines: the type's icon in Text Muted, a checkbox labelled with the type's name, and on the right its entry count (or Off) in 12 px Text Muted with tabular figures.
- Runs, under the sources: one `Card` with When Already Running (a `SegmentedControl`: Ask, Focus Existing, Stop & Restart, Run in New Tab) and its hint.
- Background, under the runs: one `Card` with Shortcut (a read-only text field that, focused, shows Press the Keys and the modifiers held, then the chord written `Ctrl+Shift+T`; Clear, `ghost`, beside it; a refusal as a `danger` `StatusMessage` under it; its hint in 12 px Text Muted) and Start with Windows (a checkbox, disabled in development builds with the reason as its hint).
- The first steps' card sits above the entry list once a folder exists: a semibold title and a Text Secondary sentence, then the shortcut field with Skip (`ghost`), then Start with Windows (`primary`) beside Skip.
- Appearance, under Background: one `Card` with Theme (a `SegmentedControl`: Auto, Light, Dark), Window Backdrop (a `SegmentedControl`: Mica, Acrylic, Solid; default Solid; unsupported options on older Windows builds are disabled with their reason as hover text), and Accent Color (a `radiogroup` of 28 px round swatches in each accent's fill, the selected one with a check and a Text Secondary ring; the last is Custom Color…, a pipette until it is picked, which opens an anchored popover with a 2D saturation/brightness square, hue slider, live preview swatch, and `#rrggbb` hex field). Each is a `Field` with its hint under it.
- About, last: one `Card` with Version (tabular figures) and Data Folder (its path in 12 px monospace Text Muted, selectable, with Open Data Folder `secondary` `sm` beside it and its hint under it).
- Run Mode in the details is a segmented control; a mode the entry can't use is disabled with its reason as hover text (Not for This Type: Terminal and Elevated on an AutoHotkey script, Detached on a registry file). A Detached run's status is `CircleArrowOutUpRight` in Text Muted, labelled Started.

## App Icon

A `>_` prompt in Signature Blue (`#51a2ff`) on the shared dark rounded tile (`#111111` fill, `#404040` border) (`src-tauri/icons/source.svg`, rendered to 1024 px, then `npm run tauri icon`).

## Terminal Panel

- Along the bottom of the content layer, under a Border, shown once there is a run. Its top edge drags to resize it (120 px at least, leaving 120 px above); its state is kept in `localStorage`.
- A 40 px bar: the run tabs on the left, then the shown run's actions (Stop while it runs, a filled `Square` in Error color; Rerun once it ended; Close once it ended or while an ongoing run is in progress), Collapse or Expand, and Maximize or Restore (`aria-pressed`). All are `ghost` icon buttons.
- A tab is the run's state icon (a spinning loader; a green check; a red cross, with its exit code in the hover text; a muted stop sign), its title in 12 px (monospace for a command line typed in development, since it's code), and its duration in tabular figures. The selected tab takes the Control fill and Text Primary, as hovered tabs do. Running tabs of ongoing scripts add an ongoing note to their hover tooltip and close immediately on middle-click, Ctrl+Shift+W, or Close (`×`); middle-clicking a finite running tab opens a confirmation `Modal` naming the tab (`Cancel`, `Stop and Close`).
- The terminal is Cascadia Mono 13 px over a transparent background, so the content layer shows through. Its palette is One Half Dark or One Half Light (`src/terminalTheme.ts`), the programs' colors rather than the app's, and changes with the theme.
- Clickable web URLs (`http://`, `https://`) and safe OSC 8 hyperlinks (`http:`, `https:`, `mailto:`) show an underline and pointer cursor on hover, plus an app-styled `xterm-hover` floating tooltip using `--color-tooltip` tokens (`Open Link`, resolved target URL, `Click to open.`).
- Find in Output (`Search`, a `ghost` icon button before the run's actions) turns into the find bar in the panel's bar: No Matches in 12 px Text Muted when nothing matches, a 28 px field 192 px wide, Previous Match and Next Match (`ArrowUp`, `ArrowDown`) and Close Find (`X`), set apart from the run's actions by a hairline.
- Collapse or Expand, Close and Find in Output show their shortcut in their tooltip.

## Tooltips

`Tooltip` follows the workspace's Tooltips section: a `--color-tooltip` chip with 12 px text, 8 px corners, no border, a shadow and an arrow pointing at its element; under it, or over it when there's no room. It centers on an element narrower than itself and starts at the left edge of a wider one. A label's later lines are `--color-on-tooltip-soft`; a shortcut follows as key caps on `--color-tooltip-key`. With `onlyWhenTruncated`, it shows only while its element is cut short. No component uses a native `title`.

## Keyboard

The window's shortcuts are matched by virtual key in `shortcuts.ts` (`windowShortcut`, `belongsToApp`, `typesIntoSearch`); FEATURES.md → Keyboard lists them. A terminal keeps every key but Ctrl+Tab and Ctrl+Shift chords. Escape in a field that reverts, a menu, a dialog or the find bar stops there.
