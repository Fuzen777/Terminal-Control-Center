import { useCallback, useEffect, useMemo, useRef, useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import { NotificationBell, NotificationHistoryDrawer, WhatsNewModal, useToast } from "@fuzen/ui/react"
import { ThemeButton, TitleBar, watchMissedNotifications, watchOpenedNotifications } from "@fuzen/ui/tauri/react"
import { Settings } from "lucide-react"
import appIconSvg from "../src-tauri/icons/source.svg?raw"
import type { AppInfo } from "./bindings/AppInfo"
import type { Entry } from "./bindings/Entry"
import type { IconColor } from "./bindings/IconColor"
import type { ResolvedVirtualFolder } from "./bindings/ResolvedVirtualFolder"
import type { RunId } from "./bindings/RunId"
import type { RunRequest } from "./bindings/RunRequest"
import type { RunStart } from "./bindings/RunStart"
import {
  hideMainWindow,
  onFocusSearch,
  onShowRun,
  openExternalUrl,
  queryKeys,
  setEntryIcon,
  setFolderIcon,
  setVirtualFolderIcon,
  showMainWindow,
} from "./api"
import { AppTitle } from "./components/AppTitle"
import { CommandDialog, type CommandToEdit } from "./components/CommandDialog"
import { CommandLineField } from "./components/CommandLineField"
import { IconPickerModal } from "./components/IconPickerModal"
import { LibrarySidebar } from "./components/LibrarySidebar"
import { RegistryConflictsDialog } from "./components/RegistryConflictsDialog"
import { SidebarItem } from "./components/Sidebar"
import { TerminalPanel } from "./components/TerminalPanel"
import {
  DeleteVirtualFolderDialog,
  RenameVirtualFolderDialog,
  VirtualFolderDialog,
} from "./components/VirtualFolderDialog"
import { DetailsDockContext, type DetailsDockSlot } from "./detailsDock"
import { useDetailsLayout } from "./detailsLayout"
import { prefersReducedMotion } from "./motion"
import { ROOM_KEPT_ABOVE, usePanelLayout } from "./panelLayout"
import { ALL_ENTRIES, type FolderNode, type Place } from "./places"
import { folderIconFor, resolveEntryVisual } from "./icons"
import { entryTitle } from "./search"
import { inTerminal, isTextEntry, neighborRun, typesIntoSearch, windowShortcut } from "./shortcuts"
import { strings } from "./strings"
import { useAppearance } from "./useAppearance"
import { useAddFolder, useConfigErrors, useEntries, useRoots, useVirtualFolders } from "./useLibrary"
import { useNotifications } from "./useNotifications"
import { useRegistryUndo } from "./useRegistryUndo"
import { useRuns } from "./useRuns"
import { useWhatsNew } from "./useWhatsNew"
import { EntriesView } from "./views/EntriesView"
import { SettingsView } from "./views/SettingsView"

type ViewId = "entries" | "settings"

type VirtualFolderModal =
  | { kind: "create"; selectOnSave: boolean }
  | { kind: "edit"; folder: ResolvedVirtualFolder }
  | { kind: "rename"; folder: ResolvedVirtualFolder }
  | { kind: "delete"; folder: ResolvedVirtualFolder }

type WhatsNewDialogState = {
  mode: "post-update" | "history"
  previousVersion: string | null
}

type IconPickerTarget =
  | { kind: "entry"; entry: Entry }
  | { kind: "folder"; node: FolderNode }
  | { kind: "virtualFolder"; folder: ResolvedVirtualFolder }

/** The list's title for a place: its name, or a category's or project's folders (`Apps › Tsundoku`). */
function placeTitle(place: Place, rootName: string | undefined, virtualFolderName: string | undefined): string {
  switch (place.kind) {
    case "all":
      return strings.places.all
    case "favorites":
      return strings.places.favorites
    case "running":
      return strings.places.running
    case "recent":
      return strings.places.recent
    case "virtualFolder":
      return virtualFolderName ?? strings.places.all
    case "folder":
      return place.folders.length > 0 ? place.folders.join(strings.places.separator) : (rootName ?? strings.places.all)
  }
}

/**
 * The window: the sidebar on the left under the app's name, and the content layer on the right under the rest of the
 * title bar, which holds the window's buttons. The window has no frame of its own, so the title bar's
 * empty space moves the window and a double-click there maximizes it.
 */
export function App() {
  // Where the full-height right-side details inspector mounts (`DetailsDock`).
  const [detailsDock, setDetailsDock] = useState<HTMLElement | null>(null)
  const mainRef = useRef<HTMLElement>(null)
  const [mainWidth, setMainWidth] = useState(0)
  const [detailsLayout, setDetailsLayout] = useDetailsLayout()
  const runs = useRuns()
  const { options: appearance, save: saveAppearance } = useAppearance()
  const { options: notifications } = useNotifications()
  const [panelLayout, setPanelLayout] = usePanelLayout()
  const panelShown = runs.runs.length > 0
  const roots = useRoots().data ?? []
  const index = useEntries().data ?? { entries: [], scanning: [], folderIcons: [] }
  const virtualFoldersQuery = useVirtualFolders()
  const virtualFolders = virtualFoldersQuery.data ?? []
  const { addFolder, adding, error: addError } = useAddFolder()
  const configErrors = useConfigErrors().data ?? []
  const [commandToEdit, setCommandToEdit] = useState<CommandToEdit | null>(null)
  const [virtualFolderModal, setVirtualFolderModal] = useState<VirtualFolderModal | null>(null)
  const [iconPicker, setIconPicker] = useState<IconPickerTarget | null>(null)
  const [notifDrawerOpen, setNotifDrawerOpen] = useState(false)
  const [whatsNewModal, setWhatsNewModal] = useState<WhatsNewDialogState | null>(null)
  // Hidden entries leave the sidebar's counts; the list shows them with Show Hidden.
  const shownEntries = index.entries.filter((entry) => !entry.hidden)
  const [view, setView] = useState<ViewId>("entries")
  const [chosenPlace, setPlace] = useState<Place>(ALL_ENTRIES)
  const [query, setQuery] = useState("")
  // A root that was removed or disabled, or a virtual folder that was deleted, takes the list back to every entry.
  const placeRoot = chosenPlace.kind === "folder" ? roots.find((root) => root.id === chosenPlace.root) : undefined
  const placeVirtualFolder =
    chosenPlace.kind === "virtualFolder" ? virtualFolders.find((folder) => folder.id === chosenPlace.id) : undefined
  const place =
    chosenPlace.kind === "folder" && !placeRoot?.enabled
      ? ALL_ENTRIES
      : chosenPlace.kind === "virtualFolder" && virtualFoldersQuery.isSuccess && !placeVirtualFolder
        ? ALL_ENTRIES
        : chosenPlace
  const searching = query.trim() !== ""
  const listTitle = searching ? strings.places.searchResults : placeTitle(place, placeRoot?.name, placeVirtualFolder?.name)

  const toast = useToast()
  const searchField = useRef<HTMLInputElement>(null)
  const queryClient = useQueryClient()
  const appInfo = queryClient.getQueryData<AppInfo>(queryKeys.appInfo)
  const startedInTray = appInfo?.startedInTray ?? false
  const whatsNew = useWhatsNew(appInfo?.version)
  const checkedWhatsNewRef = useRef(false)
  const keepHistory = notifications?.keepHistory ?? true

  /** Shows what starting `title` did: its tab, with the terminal panel open. A Detached run opens no tab: a toast says
   * it started. One in an administrator's window: a toast says its output isn't kept. A declined prompt shows nothing. */
  const showStart = (started: RunStart, title: string) => {
    switch (started.kind) {
      case "tab":
        if (panelLayout.collapsed) setPanelLayout({ ...panelLayout, collapsed: false })
        return
      case "detached":
        toast.show({ tone: "info", title: strings.runs.startedEntry(title) })
        return
      case "window":
        toast.show({ tone: "info", title: strings.runs.inWindow(title) })
        return
      case "cancelled":
        return
    }
  }

  /** Runs an entry, or shows its run in progress. */
  const runEntry = async (request: RunRequest) => showStart(await runs.startEntry(request), request.title)

  const registryUndo = useRegistryUndo({
    entries: index.entries,
    startUndo: async (entry: Entry) => {
      const title = strings.registry.undoTitle(entryTitle(entry))
      showStart(await runs.startUndo(entry.key, title), title)
    },
    showToast: toast.show,
  })

  const selectPlace = (next: Place) => {
    setPlace(next)
    setQuery("")
    setView("entries")
  }

  useEffect(() => {
    // Started by Windows at sign-in, the window waits in the tray until it's asked for.
    if (startedInTray) return
    // After the first frame is painted, so the hidden window never shows blank.
    const frame = requestAnimationFrame(() => void showMainWindow())
    return () => cancelAnimationFrame(frame)
  }, [startedInTray])

  useEffect(() => {
    const element = mainRef.current
    if (!element) return
    setMainWidth(Math.round(element.clientWidth))
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setMainWidth(Math.round(entry.contentRect.width))
    })
    observer.observe(element)
    return () => observer.disconnect()
  }, [])

  const detailsDockSlot = useMemo<DetailsDockSlot | null>(
    () =>
      detailsDock
        ? {
            element: detailsDock,
            layout: detailsLayout,
            onLayoutChange: setDetailsLayout,
            containerWidth: mainWidth,
          }
        : null,
    [detailsDock, detailsLayout, setDetailsLayout, mainWidth],
  )

  // Check once on startup whether the app updated since the last acknowledged version.
  useEffect(() => {
    const version = appInfo?.version
    const options = whatsNew.options
    if (checkedWhatsNewRef.current || !version || version === "browser" || !options) return
    checkedWhatsNewRef.current = true
    if (options.seenVersion === null) {
      void whatsNew.markSeen(version)
      return
    }
    if (options.seenVersion === version) return
    if (whatsNew.unseenReleases.length === 0) {
      void whatsNew.markSeen(version)
      return
    }
    const previousVersion = options.seenVersion
    if (options.autoOpen) {
      queueMicrotask(() => setWhatsNewModal({ mode: "post-update", previousVersion }))
    } else {
      toast.show({
        tone: "info",
        title: strings.notifications.whatsNewTitle(version),
        message: strings.notifications.whatsNewBody(previousVersion),
        action: {
          label: strings.notifications.whatsNewAction,
          onClick: () => setWhatsNewModal({ mode: "post-update", previousVersion }),
        },
      })
      void whatsNew.markSeen(version)
    }
  }, [appInfo?.version, toast, whatsNew])

  // Kept current for the listeners below, which are added once.
  const latest = useRef({
    query,
    panelLayout,
    setPanelLayout,
    runs: runs.runs,
    activeRun: runs.activeRun,
    setActiveRun: runs.setActiveRun,
    recordMissed: toast.recordMissed,
  })
  useEffect(() => {
    latest.current = {
      query,
      panelLayout,
      setPanelLayout,
      runs: runs.runs,
      activeRun: runs.activeRun,
      setActiveRun: runs.setActiveRun,
      recordMissed: toast.recordMissed,
    }
  })

  /** Shows a run's tab, opening the panel if it was collapsed. */
  const showRun = useCallback((run: RunId) => {
    const { panelLayout: layout, setPanelLayout: updateLayout, setActiveRun } = latest.current
    setActiveRun(run)
    if (layout.collapsed) updateLayout({ ...layout, collapsed: false })
  }, [])

  useEffect(() => {
    /** Puts the keyboard in the search, its text selected to be typed over, going to the list first from Settings. */
    const focusSearch = () => {
      setView("entries")
      requestAnimationFrame(() => {
        searchField.current?.focus()
        searchField.current?.select()
      })
    }
    /** The window's shortcuts (DESIGN.md → Keyboard): what a menu, a dialog, a field or a terminal didn't take. */
    const runShortcut = (event: KeyboardEvent): boolean => {
      const { panelLayout, setPanelLayout, runs, activeRun } = latest.current
      switch (windowShortcut(event, inTerminal(event.target))) {
        case "focusSearch":
          focusSearch()
          return true
        case "nextRun":
        case "previousRun": {
          const ids = runs.map(({ id }) => id)
          const next = neighborRun(ids, activeRun, event.shiftKey ? -1 : 1)
          if (next !== null) showRun(next)
          return true
        }
        case "togglePanel":
          if (runs.length > 0) setPanelLayout({ ...panelLayout, collapsed: !panelLayout.collapsed, maximized: false })
          return true
        default:
          // Find and Close belong to the terminal, which takes them itself (`TerminalPanel`).
          return false
      }
    }
    /** A character typed in the list or the sidebar goes to the search, which takes the keyboard. */
    const typeIntoSearch = (event: KeyboardEvent): boolean => {
      const target = event.target
      if (!(target instanceof Element) || !target.closest("[data-type-to-search]") || isTextEntry(target)) return false
      if (!typesIntoSearch(event)) return false
      setView("entries")
      setQuery(latest.current.query + event.key)
      requestAnimationFrame(() => searchField.current?.focus())
      return true
    }

    // The shortcut brought the window forward: the search takes the focus.
    const listeningForSearch = onFocusSearch(focusSearch)
    // A run picked in the tray's menu: its tab, with the panel open.
    const listeningForRuns = onShowRun(showRun)
    // Desktop overlay clicks and DND/fullscreen-suppressed alerts.
    const stopOpened = watchOpenedNotifications((target) => {
      if (target?.id.startsWith("run:")) {
        const runId = Number(target.id.slice(4))
        if (Number.isFinite(runId)) showRun(runId)
      }
    })
    const stopMissed = watchMissedNotifications((notification) => {
      latest.current.recordMissed({
        tone: notification.tone ?? "info",
        title: notification.title,
        message: notification.message,
        detail: notification.detail,
        app: notification.app,
        target: notification.target,
      })
    })
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector('[aria-modal="true"]')) return
      if (runShortcut(event) || typeIntoSearch(event)) {
        event.preventDefault()
        return
      }
      // Escape that nothing in the window took (a menu, a dialog, the list's selection): a search is cleared first,
      // then the window hides to the tray. Never from a terminal, whose keys are its script's.
      if (event.key !== "Escape" || inTerminal(event.target)) return
      if (event.ctrlKey || event.altKey || event.shiftKey || event.metaKey) return
      if (latest.current.query !== "") setQuery("")
      else void hideMainWindow()
    }
    window.addEventListener("keydown", onKeyDown)
    return () => {
      window.removeEventListener("keydown", onKeyDown)
      stopOpened()
      stopMissed()
      for (const listening of [listeningForSearch, listeningForRuns]) void listening.then((unlisten) => unlisten())
    }
  }, [showRun])

  const closeWhatsNew = () => {
    const version = appInfo?.version
    if (whatsNewModal?.mode === "post-update" && version && version !== "browser") {
      void whatsNew.markSeen(version)
    }
    setWhatsNewModal(null)
  }

  return (
    <div className="grid h-full grid-cols-[auto_minmax(0,1fr)]">
      {/* A character typed here goes to the search (`typeIntoSearch`). */}
      <div data-type-to-search className="flex h-full min-h-0 w-60 flex-col">
        <TitleBar
          windowControls={false}
          left={
            <div className="min-w-0 flex-1">
              <AppTitle />
            </div>
          }
        />
        <LibrarySidebar
          roots={roots}
          entries={shownEntries}
          folderIcons={index.folderIcons}
          virtualFolders={virtualFolders}
          runningCount={runs.runs.filter((run) => run.state === "running" && run.entry !== null).length}
          current={view === "entries" && !searching ? place : null}
          onSelect={selectPlace}
          onNewCommand={(root, folders) =>
            setCommandToEdit({
              root,
              original: null,
              draft: { name: "", run: "", folder: folders.join("/"), description: "" },
            })
          }
          onChangeFolderIcon={(node) => setIconPicker({ kind: "folder", node })}
          onNewVirtualFolder={() => setVirtualFolderModal({ kind: "create", selectOnSave: true })}
          onEditVirtualFolder={(folder) => setVirtualFolderModal({ kind: "edit", folder })}
          onChangeVirtualFolderIcon={(folder) => setIconPicker({ kind: "virtualFolder", folder })}
          onRenameVirtualFolder={(folder) => setVirtualFolderModal({ kind: "rename", folder })}
          onDeleteVirtualFolder={(folder) => setVirtualFolderModal({ kind: "delete", folder })}
          className="flex-1"
        />
        <ul className="shrink-0 px-2 pb-3">
          <SidebarItem
            label={strings.places.settings}
            icon={Settings}
            current={view === "settings"}
            onSelect={() => setView("settings")}
          />
        </ul>
      </div>
      <div className="flex min-h-0 flex-col">
        <TitleBar
          right={
            <>
              {keepHistory && (
                <NotificationBell
                  unreadCount={toast.unreadCount}
                  open={notifDrawerOpen}
                  onClick={() => setNotifDrawerOpen((open) => !open)}
                  label={strings.notifications.title}
                />
              )}
              <ThemeButton theme={appearance?.theme ?? "auto"} onChange={(theme) => void saveAppearance({ theme })} />
            </>
          }
        />
        <main ref={mainRef} className="relative flex min-h-0 flex-1 rounded-tl-lg border-t border-l border-line bg-surface">
          <DetailsDockContext value={detailsDockSlot}>
            <div className="flex min-h-0 min-w-0 flex-1 flex-col">
              <div
                hidden={panelShown && panelLayout.maximized}
                style={{ minHeight: ROOM_KEPT_ABOVE }}
                className="relative flex-1 overflow-hidden"
              >
                {view === "settings" ? (
                  <SettingsView
                    roots={roots}
                    onAddFolder={() => void addFolder()}
                    adding={adding}
                    addError={addError}
                    onOpenWhatsNew={() => setWhatsNewModal({ mode: "history", previousVersion: null })}
                  />
                ) : (
                  <EntriesView
                    roots={roots}
                    index={index}
                    runs={runs.runs}
                    onRun={runEntry}
                    onShowRun={(id) => {
                      runs.setActiveRun(id)
                      if (panelLayout.collapsed) setPanelLayout({ ...panelLayout, collapsed: false })
                    }}
                    place={place}
                    title={listTitle}
                    query={query}
                    onQueryChange={setQuery}
                    onAddFolder={() => void addFolder()}
                    adding={adding}
                    addError={addError}
                    configErrors={configErrors}
                    onEditCommand={setCommandToEdit}
                    virtualFolders={virtualFolders}
                    onEditVirtualFolder={(folder) => setVirtualFolderModal({ kind: "edit", folder })}
                    onNewVirtualFolder={() => setVirtualFolderModal({ kind: "create", selectOnSave: false })}
                    onChangeEntryIcon={(entry) => setIconPicker({ kind: "entry", entry })}
                    onUndoApply={registryUndo.undoApply}
                    detailsOpen={!detailsLayout.collapsed}
                    onToggleDetails={() => setDetailsLayout({ ...detailsLayout, collapsed: !detailsLayout.collapsed })}
                    searchField={searchField}
                  />
                )}
              </div>
              {import.meta.env.DEV && <CommandLineField onRun={runs.startCommandLine} />}
              {panelShown && (
                <TerminalPanel
                  runs={runs.runs}
                  activeRun={runs.activeRun}
                  onSelect={runs.setActiveRun}
                  onStop={runs.stop}
                  onRerun={(run) => void runs.rerun(run)}
                  onClose={(run) => void runs.close(run)}
                  layout={panelLayout}
                  onLayoutChange={setPanelLayout}
                />
              )}
            </div>
          </DetailsDockContext>
          <div ref={setDetailsDock} className="flex min-h-0 shrink-0" />
        </main>
        {commandToEdit && <CommandDialog command={commandToEdit} onClose={() => setCommandToEdit(null)} />}
        {virtualFolderModal?.kind === "create" && (
          <VirtualFolderDialog
            folder={null}
            onSaved={
              virtualFolderModal.selectOnSave
                ? (created) => selectPlace({ kind: "virtualFolder", id: created.id })
                : undefined
            }
            onClose={() => setVirtualFolderModal(null)}
          />
        )}
        {virtualFolderModal?.kind === "edit" && (
          <VirtualFolderDialog
            folder={
              virtualFolders.find((f) => f.id === virtualFolderModal.folder.id) ?? virtualFolderModal.folder
            }
            onChangeIcon={(folder) => setIconPicker({ kind: "virtualFolder", folder })}
            onClose={() => setVirtualFolderModal(null)}
          />
        )}
        {iconPicker && (() => {
          const liveEntry =
            iconPicker.kind === "entry"
              ? (index.entries.find(
                  (e) =>
                    e.key.root === iconPicker.entry.key.root &&
                    e.key.path === iconPicker.entry.key.path &&
                    e.key.task === iconPicker.entry.key.task,
                ) ?? iconPicker.entry)
              : null
          const liveVf =
            iconPicker.kind === "virtualFolder"
              ? (virtualFolders.find((f) => f.id === iconPicker.folder.id) ?? iconPicker.folder)
              : null
          const folderCurrent =
            iconPicker.kind === "folder"
              ? folderIconFor(iconPicker.node.root, iconPicker.node.folders, index.folderIcons)
              : null
          const targetLabel =
            iconPicker.kind === "entry"
              ? entryTitle(liveEntry!)
              : iconPicker.kind === "folder"
                ? iconPicker.node.folders.length > 0
                  ? iconPicker.node.folders.join(strings.places.separator)
                  : iconPicker.node.label
                : liveVf!.name
          const currentCustom =
            iconPicker.kind === "entry"
              ? liveEntry!.customIcon
              : iconPicker.kind === "folder"
                ? folderCurrent?.source === "custom"
                  ? folderCurrent
                  : null
                : liveVf!.icon?.source === "custom"
                  ? liveVf!.icon
                  : null
          const currentResolved =
            iconPicker.kind === "entry"
              ? resolveEntryVisual(liveEntry!, index.folderIcons, false).primary
              : iconPicker.kind === "folder"
                ? folderCurrent
                : liveVf!.icon
          const rootId =
            iconPicker.kind === "entry"
              ? liveEntry!.key.root
              : iconPicker.kind === "folder"
                ? iconPicker.node.root
                : null
          const handleSave = async (icon: string | null, color: IconColor | null) => {
            if (iconPicker.kind === "entry") {
              await setEntryIcon(liveEntry!.key, icon, color)
            } else if (iconPicker.kind === "folder") {
              await setFolderIcon(iconPicker.node.root, iconPicker.node.folders, icon, color)
            } else {
              await setVirtualFolderIcon(liveVf!.id, icon, color)
              await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
            }
          }
          return (
            <IconPickerModal
              targetLabel={targetLabel}
              currentCustom={currentCustom}
              currentResolved={currentResolved}
              rootId={rootId}
              folderIcons={index.folderIcons}
              onSave={handleSave}
              onClose={() => setIconPicker(null)}
            />
          )
        })()}
        {virtualFolderModal?.kind === "rename" && (
          <RenameVirtualFolderDialog folder={virtualFolderModal.folder} onClose={() => setVirtualFolderModal(null)} />
        )}
        {virtualFolderModal?.kind === "delete" && (
          <DeleteVirtualFolderDialog folder={virtualFolderModal.folder} onClose={() => setVirtualFolderModal(null)} />
        )}
        {registryUndo.pending && (
          <RegistryConflictsDialog
            title={entryTitle(registryUndo.pending.entry)}
            conflicts={registryUndo.pending.conflicts}
            onUndo={registryUndo.confirm}
            onClose={registryUndo.cancel}
          />
        )}
        {keepHistory && (
          <NotificationHistoryDrawer
            open={notifDrawerOpen}
            entries={toast.history}
            titleBarHeight="56px"
            reducedMotion={prefersReducedMotion()}
            title={strings.notifications.title}
            onClose={() => setNotifDrawerOpen(false)}
            onSelect={(entry) => {
              toast.markRead(entry.id)
              if (entry.target?.id.startsWith("run:")) {
                const runId = Number(entry.target.id.slice(4))
                if (Number.isFinite(runId)) showRun(runId)
              }
              setNotifDrawerOpen(false)
            }}
            onRemove={toast.removeHistory}
            onMarkAllRead={toast.markAllRead}
            onClearAll={toast.clearHistory}
          />
        )}
        {whatsNewModal && (
          <WhatsNewModal
            open
            mode={whatsNewModal.mode}
            appName={strings.appName}
            appIcon={appIconSvg}
            currentVersion={appInfo?.version ?? ""}
            previousVersion={whatsNewModal.previousVersion}
            releases={whatsNewModal.mode === "post-update" ? whatsNew.unseenReleases : whatsNew.releases}
            reducedMotion={prefersReducedMotion()}
            manageTooltips={false}
            onClose={closeWhatsNew}
            onOpenHistory={() => setWhatsNewModal({ mode: "history", previousVersion: null })}
            onOpenExternal={(url) => void openExternalUrl(url)}
          />
        )}
      </div>
    </div>
  )
}
