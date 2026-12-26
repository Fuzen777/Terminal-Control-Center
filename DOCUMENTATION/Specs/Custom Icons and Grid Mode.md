---
type: Spec
---
# Custom Icons and Grid Mode

> [!abstract]
> This spec defines a three-layer, context-smart custom icon system alongside global List, Cards, and Tiles view modes in Shirei. Users can assign any Lucide icon with a semantic color, an emoji, or a custom image or extracted Windows app icon to scripts, custom commands, folders, projects, and virtual folders. Without any manual setup, Shirei reuses existing Windows `desktop.ini` folder icons, auto-detects common project icon files on disk, and matches smart keyword icons to script actions and folder names so both mixed views and single-project script lists remain immediately scannable.

## Goal

Grid layouts provide little value when every card displays the same monochrome script-type icon, and manually customizing dozens or hundreds of individual scripts does not scale. At the same time, showing the exact same project logo on every script inside a single project (such as ten npm or batch scripts in one app folder) hides what each script actually does. Combining a unified per-entry picker with inherited project/folder logos, automatic Windows and project icon detection, and context-smart action emphasis delivers launcher-grade visual recognition while keeping sibling scripts clearly differentiated.

## Resolved Decisions

| Decision | Choice | Rationale |
| --- | --- | --- |
| Icon Resolution Model | Layered D + C (Context-Smart) | Per-entry overrides always win; otherwise mixed views show the inherited project/folder logo with a colored action sub-badge, and single-project views flip to emphasize the action. |
| Single-Project Card Emphasis | Action Icon Only (Clean) | Inside a single project, the page header already names the project, so flipping cleanly to the colored action icon avoids repeating the same stamp on every card. |
| Image and App Icon Storage and Discovery | Hybrid Storage + Windows `desktop.ini` + Project File Auto-Detect | Keeps in-root image references portable and relative in `.shirei.toml`, caches external files and extracted icons in Shirei's data folder, and reuses existing Explorer folder icons and repo icon files automatically. |
| Container Icons and Sidebar Display | Projects/Folders + Virtual Folders, Logos + Smart Keywords | Users can customize any folder, project, or virtual folder via right-click; the sidebar displays custom, `desktop.ini`, and detected project logos plus smart keyword icons on category and virtual folders. |
| Grid Mode Layouts | Three-Way Switcher (`List` \| `Cards` \| `Tiles`) | Supports compact horizontal rows (`List`), scannable detailed cards (`Cards`), and dense Stream Deck-style launcher tiles (`Tiles`). |
| View Mode Persistence | Global View Mode | One `shirei.viewMode` setting remembered across launches in `localStorage`, matching Sort's existing behavior and avoiding surprising layout shifts when moving between places. |

## Assumptions

- Per-entry and folder/project icon settings live in `.shirei.toml` via `toml_edit`, preserving comments and key order, removing keys when reset to auto, and honoring `Keep Config in the App`. Virtual folder icon settings live in `settings.json`.
- Implementation reuses existing dependencies and conventions: `lucide-react`, `tauri-plugin-dialog`, `windows-sys`, `configure::name_tokens`, `ts-rs` bindings written to `src/bindings`, and `light-dark(...)` color tokens in `src/index.css` (never raw colors in components).
- All existing entry behaviors remain identical across `List`, `Cards`, and `Tiles`: single-click selects into the right-side Details dock, double-click or Run executes (honoring Confirm Before Running and Already Running settings), right-click preserves the full context menu plus `Change Icon…`, Show Hidden dims hidden entries to 50%, and tooltips use the custom `Tooltip` component rather than native `title` attributes.
- Custom image and SVG files are always rendered through `<img>` over a sandboxed Tauri protocol (`shirei-icon`), never injected inline into the DOM and never loaded from raw filesystem URLs.
- All icon discovery, extraction, and rendering stay 100% local with zero network requests or online icon downloads.

## Scope

### In Scope

- Unified three-tab `IconPickerModal` with `Icons` (searchable curated Lucide subset + 7 semantic colors), `Emoji` (curated picks + custom emoji input + 7 tint swatches), and `Image / App Icon` (`Browse Image…`, `Extract from App / Shortcut…`, plus quick-reuse strip of already detected/cached logos), active source label, and `Reset to Auto`.
- Per-entry icon overrides for scripts and custom commands in `.shirei.toml`.
- Folder and project icon overrides in `.shirei.toml` under `[folders."..."]`.
- Automatic Windows `desktop.ini` folder icon detection (`IconResource`, `IconFile` + `IconIndex`) and caching.
- Automatic project icon file detection on disk (checked in the folder and a direct same-name subfolder).
- Smart keyword icon matching for both script actions and folder / virtual folder names.
- Virtual folder icon overrides in `settings.json` (plus picker trigger inside `VirtualFolderDialog`).
- Context-smart resolution switching between mixed views and single-project views.
- Sidebar icon display (`Logos + Smart Keywords`) and `Change Icon…` context menu items on entries, folders, projects, and virtual folders.
- Global `List` / `Cards` / `Tiles` toolbar switcher next to Sort and Details toggle, plus full grid keyboard navigation.
- Icon display across List rows, Cards, Tiles, Details header (clickable to open the picker), and Entry Settings.
- Documentation updates in `FEATURES.md`, `DESIGN.md`, and `AGENTS.md` when implemented.

### Out of Scope

- Per-place remembered view modes.
- Online icon packs, remote image URLs, or CDN-backed icon libraries.
- Animated icons or card background wallpapers.
- Manual drag-and-drop card ordering.
- Writing, creating, or modifying Windows `desktop.ini` files on disk.
- Custom icons inside the Windows system tray popup menu.

## Affected Areas

| Layer | Files / Modules | Responsibility |
| --- | --- | --- |
| Core (`shirei/core`) | New `icons/` module (`model.rs`, `smart.rs`, `detect.rs`, `cache.rs`, `windows_extract.rs`) | Icon spec parsing/formatting, smart keyword matcher, `desktop.ini` & project-file detector, bounded disk cache, Win32 icon extraction. |
| Core (`shirei/core`) | `config/model.rs`, `config/edit.rs`, `index/configure.rs`, `index/mod.rs`, `virtual_folders.rs`, `Cargo.toml` | Optional `icon` / `iconColor` on entries, commands, `[folders."..."]`, and `VirtualFolder`; `IndexSnapshot.folder_icons`; `Win32_Graphics_Gdi` feature on `windows-sys` and lightweight PNG encoding crate for cached extracted icons. |
| Tauri (`shirei/src-tauri`) | New `icons.rs`, `config.rs`, `virtual_folders.rs`, `library.rs`, `lib.rs`, `tauri.conf.json` | Custom `shirei-icon` URI scheme handler, picker browse/extract/save commands, folder/entry icon mutation commands, CSP `img-src` update. |
| UI (`shirei/src`) | `index.css`, `icons.ts`, `viewMode.ts`, `api.ts`, `strings.ts` | `--color-icon-*` tokens, curated searchable Lucide catalog & URL helpers, `shirei.viewMode` persistence, Tauri command wrappers, Title Case labels. |
| UI (`shirei/src`) | `views/EntriesView.tsx`, `components/EntryIcon.tsx`, `components/IconPickerModal.tsx`, `components/EntryRow.tsx`, `components/EntryCard.tsx`, `components/EntryTile.tsx`, `components/EntryDetails.tsx`, `components/EntrySettingsForm.tsx`, `components/LibrarySidebar.tsx`, `components/Sidebar.tsx`, `components/VirtualFolderDialog.tsx` | Context-smart icon rendering, 3-tab modal picker, Cards & Tiles components, toolbar switcher, grid keyboard navigation, sidebar icons & context menus. |
| Bindings | `shirei/src/bindings/*` | Regenerated automatically by `cargo test` via `ts-rs`. |
| Docs | `FEATURES.md`, `DESIGN.md`, `AGENTS.md` | Updated during implementation to describe new surfaces, tokens, and modules. |

## Data & State

### Stored Format in `.shirei.toml`

Optional keys on `[entries."path#task"]`, `[commands."Name"]`, and new `[folders."Apps/Shirei"]` tables:

```toml
[folders."Apps/Shirei"]
icon = "file:Apps/Shirei/shirei/src-tauri/icons/source.svg"

[entries."Apps/Shirei/Scripts/Build-Portable.cmd"]
icon = "emoji:📦"
iconColor = "blue"

[commands."Pull Workspace"]
run = "git pull"
folder = "."
icon = "lucide:git-pull-request"
iconColor = "teal"
```

- `icon` uses a readable `<scheme>:<value>` format:
  - `lucide:<name>` — key into the curated Lucide catalog.
  - `emoji:<grapheme>` — user-selected or typed emoji character(s).
  - `file:<root-relative-path>` — image file located inside the same root (forward slashes, kept portable across machines).
  - `asset:<cached-id>` — image or extracted icon managed inside Shirei's data folder cache.
- `iconColor` is optional and accepts `"blue"`, `"teal"`, `"green"`, `"amber"`, `"rose"`, `"purple"`, or `"neutral"`.
- Resetting an entry, command, or folder icon back to auto removes both `icon` and `iconColor` and prunes any table left empty.

### Stored Format in `settings.json`

`VirtualFolder` gains two optional fields defaulting to `None` so existing `settings.json` files load unchanged:

- `icon: Option<String>` (same `<scheme>:<value>` grammar, excluding `file:` since virtual folders span roots).
- `iconColor: Option<IconColor>`.

### Typed Core / TypeScript Models (`ts-rs`)

- `IconSpec`: parsed representation of `lucide`, `emoji`, `file`, or `asset`.
- `IconColor`: enum of `Blue`, `Teal`, `Green`, `Amber`, `Rose`, `Purple`, `Neutral`.
- `IconSource`: enum of `Custom`, `DesktopIni`, `ProjectFile`, `SmartKeyword`, `ProviderDefault`.
- `ResolvedIcon`: `{ spec: IconSpec, color: IconColor | null, source: IconSource, sourceDetail: string | null }`.
- `FolderIcon`: `{ root: RootId, folders: Vec<String>, icon: ResolvedIcon }`.
- `IndexSnapshot` gains `folder_icons: Vec<FolderIcon>`, computed during scan/reconfigure so the UI renders every sidebar node and card synchronously without per-item IPC calls.

### Managed Icon Cache

External images and extracted icons from `.exe`, `.lnk`, `.dll`, or `desktop.ini` targets are stored under `%LocalAppData%\io.github.fuzen777.shirei\icons\` (`.dev` for development builds):

- Raster images and extracted icons are normalized to PNG with a maximum dimension of 128×128 px.
- Validated `.svg` files picked from outside a root are copied intact by content hash.
- Extraction cache entries record `(source_path, modified_time, file_size, icon_index)` in a small index/sidecar so unchanged files are never re-extracted on subsequent launches.

### Sandboxed Icon Protocol (`shirei-icon`)

A custom URI scheme registered in `src-tauri` serves icons safely to `<img>` tags:

- `asset/<id>` serves files strictly from the managed icon cache directory.
- `root/<rootId>/<relPath>` resolves against the matching enabled root after canonicalizing and rejecting any path that escapes that root.
- Explicit MIME types (`image/png`, `image/webp`, `image/x-icon`, `image/svg+xml`) and immutable/revalidated `Cache-Control` headers are returned.
- `shirei/src-tauri/tauri.conf.json` updates `img-src` in CSP to permit `shirei-icon:` and `http://shirei-icon.localhost` alongside `'self' data:`.

### View Mode Persistence and Color Tokens

- `shirei.viewMode` in `localStorage` stores `"list"`, `"cards"`, or `"tiles"`, defaulting to `"list"`.
- `shirei/src/index.css` defines 7 semantic icon badge token sets (`--color-icon-{name}`, `--color-icon-{name}-bg`, `--color-icon-{name}-border`) using `light-dark(...)` calibrated to match Shirei's `[data-accent]` colors in both Light and Dark themes.

## Behavior & UX

### Priority Chains

- **Folder / Project Icon**:
  1. Explicit custom icon in `.shirei.toml` under `[folders."..."]`.
  2. Existing Windows folder icon read from the folder's hidden `desktop.ini` (`[.ShellClassInfo]` `IconResource` or `IconFile` + `IconIndex`).
  3. Auto-detected project icon file on disk, checking a short fixed candidate list (`src-tauri/icons/source.svg`, `src-tauri/icons/icon.ico`, `src-tauri/icons/128x128.png`, `icons/icon.svg`, `icons/icon.png`, `icon.svg`, `icon.png`, `app.ico`, `favicon.svg`, `favicon.ico`, `logo.svg`, `logo.png`) in the folder and in a direct same-name child folder (for layouts like `Shirei/shirei`).
  4. Smart keyword icon derived from the folder's name.
  5. Default folder look (root uses `Folder`; nested nodes remain minimal).
- **Virtual Folder Icon**:
  1. Explicit custom icon in `settings.json`.
  2. Smart keyword icon derived from the virtual folder's name.
  3. Default `Folders` icon.
- **Entry Icon in Mixed Views** (`All Entries`, `Favorites`, `Running`, `Recent`, `Virtual Folder`, multi-project root/category, or any active search):
  1. Explicit per-entry icon override.
  2. Inherited logo from the deepest ancestor folder/project that has a Custom, `desktop.ini`, or Project File icon, paired with a colored Smart Action corner sub-badge (or the provider icon when no action keyword matches).
  3. Smart Action icon + color directly when no ancestor folder has a logo.
  4. Default script-type (`ProviderId`) icon.
- **Entry Icon in Single-Project Context** (`place.kind === "folder"`, no active search, and either the selected folder is a leaf project or every visible entry shares the same `project`):
  1. Explicit per-entry icon override.
  2. Clean flip to the colored Smart Action icon (or default script-type icon when no action keyword matches), with no duplicate project stamp.

### Smart Keyword Mapping

Matching reuses `configure::name_tokens` (lowercase ASCII words split on separators and camelCase boundaries) so behavior stays consistent with ongoing-script detection.

| Category | Keywords | Icon | Color |
| --- | --- | --- | --- |
| Action | `dev`, `serve`, `server`, `watch`, `preview`, `live` | `Flame` | Amber |
| Action | `build`, `compile` | `Hammer` | Blue |
| Action | `portable`, `pack`, `package`, `install`, `bundle` | `Package` | Blue |
| Action | `check`, `verify`, `validate` | `CircleCheck` | Green |
| Action | `test`, `spec` | `FlaskConical` | Teal |
| Action | `lint`, `fmt`, `format`, `style` | `Sparkles` | Purple |
| Action | `release`, `deploy`, `publish` | `Rocket` | Rose |
| Action | `clean`, `prune`, `delete`, `remove`, `uninstall` | `Trash2` | Rose |
| Action | `backup`, `archive`, `extract`, `zip`, `unpack` | `Archive` | Purple |
| Action | `fix`, `repair`, `setup`, `config`, `init` | `Wrench` | Neutral |
| Action | `security`, `telemetry`, `shield`, `privacy` | `ShieldCheck` | Teal |
| Folder / Virtual Folder | `game`, `games`, `mod`, `mods` | `Gamepad2` | Amber |
| Folder / Virtual Folder | `app`, `apps`, `desktop` | `AppWindow` | Blue |
| Folder / Virtual Folder | `system`, `windows`, `os` | `ShieldCheck` | Teal |
| Folder / Virtual Folder | `tool`, `tools`, `util`, `utils`, `scripts` | `Wrench` | Neutral |
| Folder / Virtual Folder | `media`, `video`, `audio`, `image`, `images` | `Film` | Purple |
| Folder / Virtual Folder | `web`, `site`, `docs-site` | `Globe` | Blue |
| Folder / Virtual Folder | `portable`, `build`, `builds` | `Package` | Blue |
| Folder / Virtual Folder | `release`, `releases`, `deploy` | `Rocket` | Rose |
| Folder / Virtual Folder | `daily`, `maint`, `maintenance` | `Sparkles` | Purple |
| Folder / Virtual Folder | `backup`, `backups`, `archive`, `archives` | `Archive` | Purple |
| Folder / Virtual Folder | `doc`, `docs`, `note`, `notes`, `wiki` | `BookOpen` | Teal |

### View Modes and Keyboard Navigation

- A three-way `SegmentedControl` (`List` | `Cards` | `Tiles`) sits in `EntriesView`'s header `viewControls` group next to Sort and the Details dock toggle.
- **`List`**: Existing compact horizontal row with the resolved 28 px icon visual (or compact badge), `Place › Name`, 1-line summary, registry badge, last run, star, and Run button.
- **`Cards`**: Responsive CSS grid (`repeat(auto-fill, minmax(220px, 1fr))`), 40 px icon visual top-left, favorite star and Run/Confirm top-right, place breadcrumb (omitted inside a single-project view), title, 1-line summary, and a footer divider with script type (or registry badge) and last run status/time.
- **`Tiles`**: Denser launcher grid (`repeat(auto-fill, minmax(136px, 1fr))`), centered 48 px icon visual, 1–2 line centered title, compact status indicator + provider label, top-left favorite star (visible when active or hovered), and top-right hover Run button.
- **Keyboard Navigation**:
  - In `List`, Up/Down move by 1 item as today.
  - In `Cards` and `Tiles`, Left/Right move by 1 item, Up/Down move by the grid's current rendered column count, Home/End jump to the first/last item, Enter runs (respecting Confirm's second Enter), and Escape clears search, then selection, then hides the window.

### Unified Icon Picker (`IconPickerModal`)

- Opened from the Details header (clicking the icon), Entry Settings (compact icon row with `Change…` / `Reset`), the right-click menu (`Change Icon…`) on entries, folders, projects, and virtual folders, and inside `VirtualFolderDialog`.
- Header shows the target name and the currently active layer/source (for example, `Custom Override`, `From desktop.ini`, `Auto-Detected source.svg`, `Smart Keyword`, or `Script Type Default`).
- **`Icons` tab**: Live search field filtering a curated ~100-icon Lucide set (matching both icon labels and common aliases) plus the 7 semantic color swatches.
- **`Emoji` tab**: Curated emoji grid plus a small custom emoji text input and the 7 badge tint swatches.
- **`Image / App Icon` tab**: `Browse Image…` (accepts `.png`, `.svg`, `.ico`, `.webp`, `.jpg`, `.jpeg`), `Extract from App / Shortcut…` (accepts `.exe`, `.lnk`, `.dll`, `.ico`), and a quick-reuse strip of already detected project logos and cached assets.
- `Reset to Auto` clears the custom override immediately so inherited and automatic layers take over; Escape, Cancel/Close, and clicking the backdrop dismiss the modal cleanly.

## Edge Cases & Risks

- **`desktop.ini` Parsing on Windows**: `desktop.ini` files may be UTF-16LE with BOM, UTF-8, or legacy ANSI (handled via `text::decode`). Values in `IconResource` / `IconFile` can contain environment variables (`%SystemRoot%`, `%ProgramFiles%`, `%LocalAppData%`, `%UserProfile%`), relative paths, quotes, positive 0-based indices, or negative Win32 resource IDs (supported via `PrivateExtractIconsW` in `windows-sys`). Unreadable files or missing targets are silently skipped and fall through to the next layer.
- **Path Safety and SVG Handling**: Custom images larger than 2 MB are refused with a clear inline error. Root-relative `file:` paths are canonicalized and rejected if they traverse outside their root. SVG files are rendered solely inside `<img>` elements via the `shirei-icon` protocol so embedded scripts cannot execute inside the WebView.
- **Scan Performance**: Auto-detection probes only folders that actually appear in the indexed project tree (plus a direct same-name child folder), checks a short fixed candidate list, and relies on metadata-keyed extraction caching so startup scans stay fast even across large roots and unmounted drives.
- **Missing or Deleted Custom Assets**: If a referenced `file:` or `asset:` target disappears, the UI falls back seamlessly to the next auto layer rather than showing a broken-image glyph, and the picker surfaces a subtle note explaining the missing file.
- **Bundle Size**: Import an explicit curated catalog of ~100 Lucide icons rather than `import * as icons from "lucide-react"`, preserving Vite tree-shaking.
- **Backward Compatibility and Orphaned Folder Entries**: Older versions of Shirei ignore unknown `icon`, `iconColor`, and `[folders]` entries cleanly. Orphaned `[folders."..."]` keys (when a folder is renamed or removed) never break parsing or rendering.

## Open Questions

None — all design decisions are resolved.
