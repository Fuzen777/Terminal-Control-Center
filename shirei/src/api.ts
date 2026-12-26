import { Channel, invoke, isTauri } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { open as openDialog } from "@tauri-apps/plugin-dialog"
import { openUrl } from "@tauri-apps/plugin-opener"
import type { AppInfo } from "./bindings/AppInfo"
import type { AppearanceSettings } from "./bindings/AppearanceSettings"
import type { DesktopNotificationMode } from "./bindings/DesktopNotificationMode"
import type { NotificationCorner } from "./bindings/NotificationCorner"
import type { NotificationSettings } from "./bindings/NotificationSettings"
import type { WhatsNewSettings } from "./bindings/WhatsNewSettings"
import type { ArgumentPreset } from "./bindings/ArgumentPreset"
import type { BackgroundSettings } from "./bindings/BackgroundSettings"
import type { CommandDraft } from "./bindings/CommandDraft"
import type { ConfigError } from "./bindings/ConfigError"
import type { ConfigLocation } from "./bindings/ConfigLocation"
import type { EntrySetting } from "./bindings/EntrySetting"
import type { OrphanedEntry } from "./bindings/OrphanedEntry"
import type { EntryDetails } from "./bindings/EntryDetails"
import type { EntryKey } from "./bindings/EntryKey"
import type { IconColor } from "./bindings/IconColor"
import type { IconSpec } from "./bindings/IconSpec"
import type { IndexSnapshot } from "./bindings/IndexSnapshot"
import type { ResolvedTheme } from "./bindings/ResolvedTheme"
import type { Root } from "./bindings/Root"
import type { RootChanges } from "./bindings/RootChanges"
import type { RootId } from "./bindings/RootId"
import type { RunId } from "./bindings/RunId"
import type { RunInfo } from "./bindings/RunInfo"
import type { ProviderId } from "./bindings/ProviderId"
import type { RegistryChange } from "./bindings/RegistryChange"
import type { RegistryConflict } from "./bindings/RegistryConflict"
import type { ResolvedVirtualFolder } from "./bindings/ResolvedVirtualFolder"
import type { RunRequest } from "./bindings/RunRequest"
import type { RunStart } from "./bindings/RunStart"
import type { RunsSettings } from "./bindings/RunsSettings"
import type { Shortcut } from "./bindings/Shortcut"
import type { SourceSetting } from "./bindings/SourceSetting"
import type { VirtualFolderDraft } from "./bindings/VirtualFolderDraft"
import type { VirtualFolderId } from "./bindings/VirtualFolderId"
import { strings } from "./strings"

/*
  The only place the UI calls the Rust side or any Tauri API. Types come from src/bindings, generated from the Rust core.
  Outside Tauri (the UI opened in a plain browser to check a layout), reads return stand-ins and actions do nothing,
  instead of everything failing.
*/

export const queryKeys = {
  appInfo: ["app-info"],
  roots: ["roots"],
  entries: ["entries"],
  /** One entry's details: `[...entryDetails, entryId]`. */
  entryDetails: ["entry-details"],
  /** One entry's command line with some arguments: `[...commandLine, entryId, arguments]`. */
  commandLine: ["command-line"],
  configErrors: ["config-errors"],
  /** One root's ignore globs: `[...ignoreGlobs, rootId]`. */
  ignoreGlobs: ["ignore-globs"],
  /** One root's orphaned settings: `[...orphanedEntries, rootId]`. */
  orphanedEntries: ["orphaned-entries"],
  sources: ["sources"],
  virtualFolders: ["virtual-folders"],
  runs: ["runs-settings"],
  background: ["background"],
  appearance: ["appearance"],
  whatsNew: ["whats-new"],
  notifications: ["notifications"],
  cachedIcons: ["cached-icons"],
} as const

/** What a browser shows in place of the app's answers. */
const BROWSER_APP_INFO: AppInfo = {
  version: "browser",
  supportsMicaBackdrop: false,
  supportsAcrylicBackdrop: false,
  windowsBuild: 0,
  startedInTray: false,
  dataFolder: "",
  systemTheme: null,
}

export function getAppInfo(): Promise<AppInfo> {
  if (!isTauri()) return Promise.resolve(BROWSER_APP_INFO)
  return invoke<AppInfo>("app_info")
}

/** Shows the data folder, its settings.json selected, in the default folder app. */
export async function openDataFolder(): Promise<void> {
  if (!isTauri()) return
  await invoke("open_data_folder")
}

/** Opens an external web or mailto link in the system's default handler. */
export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauri()) {
    window.open(url, "_blank", "noopener,noreferrer")
    return
  }
  await openUrl(url)
}

/** The window starts hidden (tauri.conf.json); the UI shows it once its first frame is painted. */
export async function showMainWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().show()
}

/** Hides the window to the tray, as Escape does with nothing left to close. */
export async function hideMainWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().hide()
}

/** Sent by the app with a run's `RunInfo` when it starts or ends. */
const RUN_CHANGED_EVENT = "run-changed"

/** Sent by the app with a run's `RunInfo` once a run closed while in progress has stopped ending. */
const RUN_CLOSED_EVENT = "run-closed"

/** Every run, oldest first: in progress, and finished until closed. */
export function listRuns(): Promise<RunInfo[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<RunInfo[]>("list_runs")
}

/** Calls `handler` with a run's state when it starts or ends. */
export function onRunChanged(handler: (run: RunInfo) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<RunInfo>(RUN_CHANGED_EVENT, (event) => handler(event.payload))
}

/** Calls `handler` once a run closed while in progress has stopped ending. */
export function onRunClosed(handler: (run: RunInfo) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<RunInfo>(RUN_CLOSED_EVENT, (event) => handler(event.payload))
}

/** Development only: runs `text` with `cmd` in the home folder, as if typed at its prompt. */
export function runCommandLine(text: string): Promise<RunInfo> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunInfo>("run_command_line", { text })
}

/** A terminal attached to a run, until `stop`: what arrives after that is dropped. */
export interface RunAttachment {
  stop: () => void
}

/**
 * Sends `onOutput` the run's output so far, in one call, then its output as it comes. The app sends raw bytes, which
 * arrive as an `ArrayBuffer`. Replaces the terminal attached to the run before.
 */
export async function attachRun(run: RunId, onOutput: (bytes: Uint8Array) => void): Promise<RunAttachment> {
  let attached = true
  if (!isTauri()) return { stop: () => {} }
  const channel = new Channel<ArrayBuffer>()
  channel.onmessage = (message) => {
    if (attached) onOutput(new Uint8Array(message))
  }
  await invoke("attach_run", { run, channel })
  return {
    stop: () => {
      attached = false
    },
  }
}

/** Stops sending a run's output; the app keeps it for the next attach. */
export async function detachRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("detach_run", { run })
}

/** Sends what was typed in a run's terminal to its program. */
export async function writeRun(run: RunId, text: string): Promise<void> {
  if (!isTauri()) return
  await invoke("write_run", { run, text })
}

/** Gives a run's pseudo-console its terminal's size, in character cells. */
export async function resizeRun(run: RunId, columns: number, rows: number): Promise<void> {
  if (!isTauri()) return
  await invoke("resize_run", { run, columns, rows })
}

/** Ends a run and everything it started. */
export async function stopRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("stop_run", { run })
}

/** Starts a finished run again, in its tab. */
export async function restartRun(run: RunId): Promise<RunInfo> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunInfo>("restart_run", { run })
}

/** Forgets a run, stopping it first if it still runs. */
export async function closeRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("close_run", { run })
}

/** Settings → Runs: what running an entry does when it already has a live terminal tab. */
export function runsOptions(): Promise<RunsSettings> {
  if (!isTauri()) return Promise.resolve({ alreadyRunning: "ask" })
  return invoke<RunsSettings>("runs_options")
}

/** Saves Settings → Runs. Gives the settings as saved. */
export function saveRunsOptions(options: RunsSettings): Promise<RunsSettings> {
  if (!isTauri()) return Promise.resolve(options)
  return invoke<RunsSettings>("save_runs_options", { options })
}
/** Sent by the app, with nothing more, when the entries change or a scan starts or ends. */
const INDEX_CHANGED_EVENT = "index-changed"

/** The folders searched for entries, in the order they were added. */
export function listRoots(): Promise<Root[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<Root[]>("list_roots")
}

/** Asks for a folder with Windows' folder dialog; null when the user cancels. */
export async function pickFolder(title: string): Promise<string | null> {
  if (!isTauri()) return null
  return openDialog({ directory: true, multiple: false, title })
}

/** Adds a folder as a root, which the app then scans. Fails with a `RootError`. */
export function addRoot(path: string): Promise<Root> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<Root>("add_root", { path })
}

/** Changes a root's name, Enabled or Project Depth. Fails with a `RootError`. */
export function updateRoot(id: RootId, changes: RootChanges): Promise<Root> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<Root>("update_root", { id, changes })
}

/** Removes a root and its entries. Fails with a `RootError`. */
export async function removeRoot(id: RootId): Promise<void> {
  if (!isTauri()) return
  await invoke("remove_root", { id })
}

/** Every entry of every enabled root, and the roots being scanned. */
export function listEntries(): Promise<IndexSnapshot> {
  if (!isTauri()) return Promise.resolve({ entries: [], scanning: [], folderIcons: [] })
  return invoke<IndexSnapshot>("list_entries")
}

/** Scans every enabled root again; resolves once done. */
export async function rescanRoots(): Promise<void> {
  if (!isTauri()) return
  await invoke("rescan_roots")
}

/** Calls `handler` when the entries change or a scan starts or ends. */
export function onIndexChanged(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen(INDEX_CHANGED_EVENT, () => handler())
}

/** Starts an entry in a new tab, or, unless `another`, gives its run in progress to show; a Detached entry starts with
 * no tab. Fails with an `EntryError`. */
export function runEntry(request: RunRequest): Promise<RunStart> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunStart>("run_entry", { request })
}

/** Every script type, with whether it is on (Settings → Sources). */
export function listSources(): Promise<SourceSetting[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<SourceSetting[]>("sources")
}

/** Switches a type on or off; every root is scanned again in the background. Gives the types as they now are. */
export function setSource(provider: ProviderId, enabled: boolean): Promise<SourceSetting[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<SourceSetting[]>("set_source", { provider, enabled })
}

/** The entry's file and its history. Fails with an `EntryError`. */
export function entryDetails(entry: EntryKey): Promise<EntryDetails> {
  if (!isTauri()) {
    return Promise.resolve({
      path: entry.path,
      history: { lastArguments: null, runs: [] },
      canUndo: false,
      guidance: { kind: "none" },
      source: null,
    })
  }
  return invoke<EntryDetails>("entry_details", { entry })
}

/** The command line a run of the entry would have with `arguments`; null for those of its last run. */
export function entryCommandLine(entry: EntryKey, argumentsText: string | null): Promise<string> {
  if (!isTauri()) return Promise.resolve("")
  return invoke<string>("command_line", { entry, arguments: argumentsText })
}

/** Opens the entry's file in an editor, never running it. Fails with an `EntryError`. */
export async function openInEditor(entry: EntryKey): Promise<void> {
  if (!isTauri()) return
  await invoke("open_in_editor", { entry })
}

/** Shows the entry's file, selected, in the default folder app. Fails with an `EntryError`. */
export async function revealInFolder(entry: EntryKey): Promise<void> {
  if (!isTauri()) return
  await invoke("reveal_in_folder", { entry })
}

/** Sent by the app with a `RegistryChange` once an import or an undo of a registry file ended. */
const REGISTRY_CHANGED_EVENT = "registry-changed"

/** Sent by the app with the entry (or null) once a run in an administrator's window of its own ended. */
const ELEVATED_RUN_ENDED_EVENT = "elevated-run-ended"

/** What changed since the registry file's latest import, which undoing it would overwrite. Fails with an
 * `EntryError`. */
export function registryUndoConflicts(entry: EntryKey): Promise<RegistryConflict[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<RegistryConflict[]>("registry_undo_conflicts", { entry })
}

/** Undoes the registry file's latest import, in a tab named `title` (or an administrator's window). Fails with an
 * `EntryError`. */
export function undoRegistry(entry: EntryKey, title: string): Promise<RunStart> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunStart>("undo_registry", { entry, title })
}

/** Calls `handler` once an import or an undo of a registry file ended. */
export function onRegistryChanged(handler: (change: RegistryChange) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<RegistryChange>(REGISTRY_CHANGED_EVENT, (event) => handler(event.payload))
}

/** Calls `handler` once a run in an administrator's window ended: no `run-changed` tells of it. */
export function onElevatedRunEnded(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen(ELEVATED_RUN_ENDED_EVENT, () => handler())
}

/** Sent by the app, with nothing more, when a root's config starts or stops failing to parse. */
const CONFIG_ERROR_EVENT = "config-error"

/** Changes one of an entry's settings in its root's config. Fails with a `ConfigWriteError`. */
export async function setEntrySetting(entry: EntryKey, setting: EntrySetting): Promise<void> {
  if (!isTauri()) return
  await invoke("set_entry_setting", { entry, setting })
}

/** Adds a preset to an entry's, or replaces the one with its name. Fails with a `ConfigWriteError`. */
export async function savePreset(entry: EntryKey, preset: ArgumentPreset): Promise<void> {
  if (!isTauri()) return
  await invoke("save_preset", { entry, preset })
}

export async function removePreset(entry: EntryKey, preset: string): Promise<void> {
  if (!isTauri()) return
  await invoke("remove_preset", { entry, preset })
}

/** Writes a custom command; `original` is its name before an edit, null for a new one. Fails with a `ConfigWriteError`. */
export async function saveCommand(root: RootId, original: string | null, command: CommandDraft): Promise<void> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  await invoke("save_command", { root, original, command })
}

export async function removeCommand(root: RootId, name: string): Promise<void> {
  if (!isTauri()) return
  await invoke("remove_command", { root, name })
}

/** A root's ignore globs, as its config has them. */
export function ignoreGlobs(root: RootId): Promise<string[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<string[]>("ignore_globs", { root })
}

/** Replaces a root's ignore globs, then the app scans it with them. Fails with a `ConfigWriteError`. */
export async function setIgnoreGlobs(root: RootId, globs: string[]): Promise<void> {
  if (!isTauri()) return
  await invoke("set_ignore_globs", { root, globs })
}

/** The settings in a root's config that no entry has, each with the entries it may now be. */
export function orphanedEntries(root: RootId): Promise<OrphanedEntry[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<OrphanedEntry[]>("orphaned_entries", { root })
}

/** Gives orphaned settings to another entry, named as the config names it. Fails with a `ConfigWriteError`. */
export async function relinkEntry(root: RootId, from: string, to: string): Promise<void> {
  if (!isTauri()) return
  await invoke("relink_entry", { root, from, to })
}

/** Removes an entry's settings from its root's config. Fails with a `ConfigWriteError`. */
export async function removeEntrySettings(root: RootId, key: string): Promise<void> {
  if (!isTauri()) return
  await invoke("remove_entry_settings", { root, key })
}

/** Moves a root's config into the root or the app. Fails with a `ConfigWriteError`: `bothExist` asks for `keep`. */
export function setConfigLocation(root: RootId, location: ConfigLocation, keep: ConfigLocation | null): Promise<Root> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<Root>("set_config_location", { root, location, keep })
}

/** Every root's config that doesn't parse now. */
export function configErrors(): Promise<ConfigError[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<ConfigError[]>("config_errors")
}

/** Calls `handler` when a root's config starts or stops failing to parse. */
export function onConfigError(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen(CONFIG_ERROR_EVENT, () => handler())
}

/** Sent by the app when the shortcut brings the window forward. */
const FOCUS_SEARCH_EVENT = "focus-search"

/** Sent by the app with a run's id when its item in the tray's menu is picked. */
const SHOW_RUN_EVENT = "show-run"

/** Calls `handler` when the shortcut brings the window forward: the search field takes the focus. */
export function onFocusSearch(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen(FOCUS_SEARCH_EVENT, () => handler())
}

/** Calls `handler` with a run picked in the tray's menu: its tab is shown. */
export function onShowRun(handler: (run: RunId) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<RunId>(SHOW_RUN_EVENT, (event) => handler(event.payload))
}

/** Settings → Background: the shortcut, Start with Windows, and whether the first run's steps are done. */
export function backgroundOptions(): Promise<BackgroundSettings> {
  if (!isTauri()) return Promise.resolve({ shortcut: null, startWithWindows: false, setupDone: true })
  return invoke<BackgroundSettings>("background_options")
}

/** Saves Start with Windows (release builds only) and whether the first run's steps are done; the shortcut is
 * `changeShortcut`'s. Gives the settings as saved. */
export function saveBackgroundOptions(options: BackgroundSettings): Promise<BackgroundSettings> {
  if (!isTauri()) return Promise.resolve(options)
  return invoke<BackgroundSettings>("save_background_options", { options })
}

/** Registers another shortcut, or none. Fails with a `ShortcutError`, keeping the old one. */
export function changeShortcut(shortcut: Shortcut | null): Promise<BackgroundSettings> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<BackgroundSettings>("change_shortcut", { shortcut })
}

/** Settings → About: What's New dialog state. */
export function whatsNewOptions(): Promise<WhatsNewSettings> {
  if (!isTauri()) return Promise.resolve({ seenVersion: null, autoOpen: true })
  return invoke<WhatsNewSettings>("whats_new_options")
}

/** Saves Settings → About's What's New state. */
export function saveWhatsNewOptions(options: WhatsNewSettings): Promise<WhatsNewSettings> {
  if (!isTauri()) return Promise.resolve(options)
  return invoke<WhatsNewSettings>("save_whats_new_options", { options })
}

const DEFAULT_NOTIFICATIONS: NotificationSettings = {
  desktopMode: "custom" satisfies DesktopNotificationMode,
  corner: "br" satisfies NotificationCorner,
  showCountdown: true,
  sound: false,
  keepHistory: true,
  notifySucceeded: true,
  notifyFailed: true,
}

/** Settings → Notifications. */
export function notificationOptions(): Promise<NotificationSettings> {
  if (!isTauri()) return Promise.resolve(DEFAULT_NOTIFICATIONS)
  return invoke<NotificationSettings>("notification_options")
}

/** Saves Settings → Notifications and pushes updates to the live overlay plugin. */
export function saveNotificationOptions(options: NotificationSettings): Promise<NotificationSettings> {
  if (!isTauri()) return Promise.resolve(options)
  return invoke<NotificationSettings>("save_notification_options", { options })
}

/** Fires a sample desktop notification using the active desktop mode. */
export async function sendTestNotification(): Promise<void> {
  if (!isTauri()) return
  await invoke("send_test_notification")
}

const APPEARANCE_CHANGED_EVENT = "appearance-changed"

/** Calls `handler` inside the toast overlay window when Settings → Appearance changes. */
export function onAppearanceChanged(handler: (appearance: AppearanceSettings) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<AppearanceSettings>(APPEARANCE_CHANGED_EVENT, (event) => handler(event.payload))
}

/** Settings → Appearance, as a browser shows it: the defaults. */
const BROWSER_APPEARANCE: AppearanceSettings = {
  theme: "auto",
  backdrop: "solid",
  accent: "blue",
  customAccent: "#155dfc",
}

/** Settings → Appearance: the theme and the accent. */
export function appearanceOptions(): Promise<AppearanceSettings> {
  if (!isTauri()) return Promise.resolve(BROWSER_APPEARANCE)
  return invoke<AppearanceSettings>("appearance_options")
}

/** Sent by the app with the resolved Windows theme when it changes under Auto or resyncs on show. */
const SYSTEM_THEME_CHANGED_EVENT = "system-theme-changed"

/** Calls `handler` when Windows' resolved light/dark mode updates. */
export function onSystemThemeChanged(handler: (theme: ResolvedTheme) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<ResolvedTheme>(SYSTEM_THEME_CHANGED_EVENT, (event) => handler(event.payload))
}

/** Saves Settings → Appearance, which also gives the window the theme, and gives the options as saved. */
export function saveAppearanceOptions(options: AppearanceSettings): Promise<AppearanceSettings> {
  if (!isTauri()) return Promise.resolve(options)
  return invoke<AppearanceSettings>("save_appearance_options", { options })
}

/** Every virtual folder, resolved against the live index. */
export function listVirtualFolders(): Promise<ResolvedVirtualFolder[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<ResolvedVirtualFolder[]>("list_virtual_folders")
}

/** Creates a virtual folder. Fails with a `VirtualFolderError`. */
export function createVirtualFolder(draft: VirtualFolderDraft): Promise<ResolvedVirtualFolder> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<ResolvedVirtualFolder>("create_virtual_folder", { draft })
}

/** Updates a virtual folder's name and pattern rules, preserving manual entries. Fails with a `VirtualFolderError`. */
export function updateVirtualFolder(id: VirtualFolderId, draft: VirtualFolderDraft): Promise<ResolvedVirtualFolder> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<ResolvedVirtualFolder>("update_virtual_folder", { id, draft })
}

/** Renames a virtual folder. Fails with a `VirtualFolderError`. */
export function renameVirtualFolder(id: VirtualFolderId, name: string): Promise<ResolvedVirtualFolder> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<ResolvedVirtualFolder>("rename_virtual_folder", { id, name })
}

/** Deletes a virtual folder without touching any script or file on disk. Fails with a `VirtualFolderError`. */
export async function deleteVirtualFolder(id: VirtualFolderId): Promise<void> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  await invoke("delete_virtual_folder", { id })
}

/** Adds or removes an entry's manual membership in a virtual folder. Fails with a `VirtualFolderError`. */
export function setVirtualFolderEntry(
  id: VirtualFolderId,
  entry: EntryKey,
  member: boolean,
): Promise<ResolvedVirtualFolder> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<ResolvedVirtualFolder>("set_virtual_folder_entry", { id, entry, member })
}

/** Opens a file dialog to choose a custom icon image. */
export async function pickIconImage(title: string): Promise<string | null> {
  if (!isTauri()) return null
  return openDialog({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: strings.icons.browseImageFilter, extensions: ["png", "svg", "ico", "webp", "jpg", "jpeg"] }],
  })
}

/** Opens a file dialog to choose an `.exe`, `.lnk`, `.dll`, or `.ico` file for icon extraction. */
export async function pickIconBinary(title: string): Promise<string | null> {
  if (!isTauri()) return null
  return openDialog({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: strings.icons.extractAppFilter, extensions: ["exe", "lnk", "dll", "ico"] }],
  })
}

/** Sets or clears a custom icon on an entry or custom command. */
export async function setEntryIcon(entry: EntryKey, icon: string | null, iconColor: IconColor | null): Promise<void> {
  if (!isTauri()) return
  await invoke("set_entry_icon", { entry, icon, iconColor })
}

/** Sets or clears a custom icon on a root, category, or project folder (`folders = []` for the root itself). */
export async function setFolderIcon(
  root: RootId,
  folders: string[],
  icon: string | null,
  iconColor: IconColor | null,
): Promise<void> {
  if (!isTauri()) return
  await invoke("set_folder_icon", { root, folders, icon, iconColor })
}

/** Sets or clears a custom icon on a virtual folder in `settings.json`. */
export function setVirtualFolderIcon(
  id: VirtualFolderId,
  icon: string | null,
  iconColor: IconColor | null,
): Promise<ResolvedVirtualFolder> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<ResolvedVirtualFolder>("set_virtual_folder_icon", { id, icon, iconColor })
}

/** Imports an image (keeping in-root files relative and copying external ones into the managed cache). */
export function importIconImage(source: string, root: RootId | null): Promise<IconSpec> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<IconSpec>("import_icon_image", { source, root })
}

/** Extracts an icon from an `.exe`, `.lnk`, `.dll`, or `.ico` file into the managed icon cache. */
export function extractAppIcon(source: string, index = 0): Promise<IconSpec> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<IconSpec>("extract_app_icon", { source, index })
}

/** Lists cached custom/extracted icon asset filenames. */
export function listCachedIcons(): Promise<string[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<string[]>("list_cached_icons")
}
