import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type Ref } from "react"
import { useQueryClient } from "@tanstack/react-query"
import {
  ClipboardCopy,
  Copy,
  CopyPlus,
  Eye,
  EyeOff,
  FilePen,
  FolderMinus,
  FolderOpen,
  FolderPlus,
  Folders,
  FolderSearch,
  Grid2x2,
  Grid3x3,
  History,
  List,
  LoaderCircle,
  Palette,
  PanelRightClose,
  PanelRightOpen,
  Play,
  RefreshCw,
  Search,
  SearchX,
  Star,
  StarOff,
  Terminal,
  Trash2,
  type LucideIcon,
} from "lucide-react"
import type { ConfigError } from "../bindings/ConfigError"
import type { Entry } from "../bindings/Entry"
import type { EntryKey } from "../bindings/EntryKey"
import type { EntrySetting } from "../bindings/EntrySetting"
import type { IndexSnapshot } from "../bindings/IndexSnapshot"
import type { ProviderId } from "../bindings/ProviderId"
import type { ResolvedVirtualFolder } from "../bindings/ResolvedVirtualFolder"
import type { Root } from "../bindings/Root"
import type { RunId } from "../bindings/RunId"
import type { RunInfo } from "../bindings/RunInfo"
import type { RunningOverride } from "../bindings/RunningOverride"
import type { RunRequest } from "../bindings/RunRequest"
import {
  entryCommandLine,
  entryDetails,
  openInEditor,
  queryKeys,
  removeCommand,
  removePreset,
  rescanRoots,
  revealInFolder,
  savePreset,
  setEntryIcon,
  setEntrySetting,
  setVirtualFolderEntry,
} from "../api"
import { Button } from "../components/Button"
import { ContextMenu } from "../components/ContextMenu"
import { DetailsDock } from "../components/DetailsDock"
import { EmptyState } from "../components/EmptyState"
import { EntryCard } from "../components/EntryCard"
import { EntryDetails } from "../components/EntryDetails"
import { EntryRow } from "../components/EntryRow"
import { EntryTile } from "../components/EntryTile"
import { Checkbox, TextInput } from "../components/Field"
import { IconButton } from "../components/IconButton"
import type { MenuItem } from "../components/Menu"
import { Modal } from "../components/Modal"
import { Page } from "../components/Page"
import { SetupSteps } from "../components/SetupSteps"
import { StatusMessage } from "../components/StatusMessage"
import type { CommandToEdit } from "../components/CommandDialog"
import { AssignVirtualFoldersDialog } from "../components/VirtualFolderDialog"
import { SegmentedControl, ToggleButton } from "../components/SegmentedControl"
import { ActiveTypeChips, TypeFilterDropdown, type TypeOption } from "../components/TypeFilterDropdown"
import {
  describeConfigError,
  describeEntryError,
  describeUnexpected,
  describeVirtualFolderError,
  type ErrorDescription,
} from "../errors"
import { entriesIn, entryId, type Place } from "../places"
import { canRun, providerOrder, runLabel } from "../providers"
import { entryTitle, searchEntries } from "../search"
import { compareFor, entrySorts, readSort, saveSort, type EntrySort } from "../sort"
import { strings } from "../strings"
import {
  EMPTY_TYPE_FILTERS,
  isTypeFiltered,
  matchesTypeFilter,
  readTypeFilters,
  saveTypeFilters,
  type TypeFilters,
} from "../typeFilters"
import { isSingleProjectContext, resolveEntryVisual } from "../icons"
import { entryViewModes, readViewMode, saveViewMode, type EntryViewMode } from "../viewMode"
import { useToast } from "@fuzen/ui/react"
import { useNow } from "../useNow"
import { useRunsSettings } from "../useRunsSettings"

/** How often the rows' "3 min ago" is brought up to date. */
const TIME_AGO_INTERVAL_MS = 30_000


/** The DOM id of an entry's row, which the list names as its selected option. */
function rowId(id: string): string {
  return `entry-${id}`
}

/** A failure that isn't the app's: the clipboard refusing the text. */
class NotCopiedError extends Error {}

interface EntriesViewProps {
  roots: readonly Root[]
  index: IndexSnapshot
  /** The app's runs, to know which entries are running. */
  runs: readonly RunInfo[]
  /** Runs an entry, or shows its run in progress. Fails with an `EntryError`. */
  onRun: (request: RunRequest) => Promise<void>
  /** Focuses an existing terminal tab directly without prompting or restarting. */
  onShowRun: (run: RunId) => void
  place: Place
  /** The list's title: where it is, or Search Results. */
  title: string
  query: string
  onQueryChange: (query: string) => void
  onAddFolder: () => void
  adding: boolean
  addError: ErrorDescription | null
  /** Roots' configs that don't parse, shown above the list. */
  configErrors: readonly ConfigError[]
  /** Opens Edit Command… on a custom command. */
  onEditCommand: (command: CommandToEdit) => void
  virtualFolders: readonly ResolvedVirtualFolder[]
  onEditVirtualFolder: (folder: ResolvedVirtualFolder) => void
  onNewVirtualFolder: () => void
  onChangeEntryIcon: (entry: Entry) => void
  /** Undoes a registry file's latest import, asking first when that overwrites later changes. Fails with an
   * `EntryError`. */
  onUndoApply: (entry: Entry) => Promise<void>
  detailsOpen: boolean
  onToggleDetails: () => void
  /** The search field, which the shortcut focuses. */
  searchField?: Ref<HTMLInputElement>
}

/**
 * The list of entries: a place's, or every root's matching the search, by the chosen sort or by best match. A click
 * selects a row and shows its details below; Enter or a double-click runs it; the arrow keys move the selection from
 * the search field or the list.
 */
export function EntriesView({
  roots,
  index,
  runs,
  onRun,
  onShowRun,
  place,
  title,
  query,
  onQueryChange,
  onAddFolder,
  adding,
  addError,
  configErrors,
  onEditCommand,
  virtualFolders,
  onEditVirtualFolder,
  onNewVirtualFolder,
  onChangeEntryIcon,
  onUndoApply,
  detailsOpen,
  onToggleDetails,
  searchField,
}: EntriesViewProps) {
  const queryClient = useQueryClient()
  const toast = useToast()
  const now = useNow(TIME_AGO_INTERVAL_MS)
  const [typeFilters, setTypeFilters] = useState<TypeFilters>(readTypeFilters)
  const [sort, setSort] = useState<EntrySort>(readSort)
  const [viewMode, setViewMode] = useState<EntryViewMode>(readViewMode)
  const listRef = useRef<HTMLUListElement>(null)
  const [rescanning, setRescanning] = useState(false)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  /** The Arguments field's text of each entry whose field was changed, by `entryId`. */
  const [drafts, setDrafts] = useState<ReadonlyMap<string, string>>(new Map())
  /** Why the last action on an entry failed, shown in its details. */
  const [failure, setFailure] = useState<{ id: string; error: ErrorDescription } | null>(null)
  const [menu, setMenu] = useState<{ entry: Entry; at: { x: number; y: number } } | null>(null)
  const [showHidden, setShowHidden] = useState(false)
  /** The entry whose Run was pressed once and asks to be pressed again (Confirm Before Running), by `entryId`. */
  const [armedId, setArmedId] = useState<string | null>(null)
  const [alreadyRunningPrompt, setAlreadyRunningPrompt] = useState<{ entry: Entry; runId: RunId } | null>(null)
  const [rememberChoice, setRememberChoice] = useState(false)
  const [assigningEntryKey, setAssigningEntryKey] = useState<EntryKey | null>(null)
  const runsSettings = useRunsSettings()
  const alreadyRunning = runsSettings.options?.alreadyRunning ?? "ask"
  const searching = query.trim() !== ""
  const currentVirtualFolder =
    place.kind === "virtualFolder" ? virtualFolders.find((folder) => folder.id === place.id) : undefined
  const assigningEntry =
    assigningEntryKey !== null
      ? (index.entries.find((entry) => entryId(entry.key) === entryId(assigningEntryKey)) ?? null)
      : null

  const runningRunByEntry = useMemo(() => {
    const map = new Map<string, RunId>()
    for (const run of runs) {
      if (run.state === "running" && run.entry !== null) map.set(entryId(run.entry), run.id)
    }
    return map
  }, [runs])

  const running = useMemo(() => new Set(runningRunByEntry.keys()), [runningRunByEntry])

  const showsExistingRun = (entry: Entry) =>
    runningRunByEntry.has(entryId(entry.key)) && (entry.provider === "registry" || alreadyRunning === "focusExisting")

  const visible = useMemo(
    () => (showHidden ? index.entries : index.entries.filter((entry) => !entry.hidden)),
    [showHidden, index.entries],
  )
  const inPlace = useMemo(
    () => (searching ? visible : entriesIn(place, visible, running, virtualFolders)),
    [searching, visible, place, running, virtualFolders],
  )
  const matchingSearch = useMemo(
    () => searchEntries(inPlace, query, compareFor(sort)),
    [inPlace, query, sort],
  )
  const shown = useMemo(
    () => matchingSearch.filter((entry: Entry) => matchesTypeFilter(entry.provider, typeFilters)),
    [matchingSearch, typeFilters],
  )
  // Every type any entry has (plus any active include/exclude so it stays clearable), with counts matching search/place.
  const typeOptions = useMemo<TypeOption[]>(() => {
    const present = new Set<ProviderId>([
      ...index.entries.map((entry) => entry.provider),
      ...typeFilters.include,
      ...typeFilters.exclude,
    ])
    const counts = new Map<ProviderId, number>()
    for (const entry of matchingSearch) {
      counts.set(entry.provider, (counts.get(entry.provider) ?? 0) + 1)
    }
    return providerOrder
      .filter((type) => present.has(type))
      .map((type) => ({ type, count: counts.get(type) ?? 0 }))
  }, [index.entries, matchingSearch, typeFilters])
  const showTypeFilter = typeOptions.length > 1 || isTypeFiltered(typeFilters)
  const singleProject = useMemo(
    () => isSingleProjectContext(place, searching, shown, index.folderIcons),
    [place, searching, shown, index.folderIcons],
  )
  const selected = shown.find((entry) => entryId(entry.key) === selectedId) ?? null

  // A new search selects its top hit, so Enter runs it.
  const [searchedFor, setSearchedFor] = useState(query)
  if (query !== searchedFor) {
    setSearchedFor(query)
    if (query.trim() !== "") setSelectedId(shown[0] ? entryId(shown[0].key) : null)
  }

  useEffect(() => {
    if (selectedId !== null) document.getElementById(rowId(selectedId))?.scrollIntoView({ block: "nearest" })
  }, [selectedId])

  // A Confirm turns back into Run on a click anywhere but a Run or a Confirm.
  useEffect(() => {
    if (armedId === null) return
    const disarm = (event: MouseEvent) => {
      if (!(event.target as Element | null)?.closest("[data-confirm-run]")) setArmedId(null)
    }
    document.addEventListener("mousedown", disarm)
    return () => document.removeEventListener("mousedown", disarm)
  }, [armedId])

  const select = (entry: Entry | undefined) => {
    if (!entry) return
    setSelectedId(entryId(entry.key))
    setArmedId(null)
  }

  /** Does `action` on `entry`, saying in its details why when it fails. */
  const attempt = async (
    entry: Entry,
    action: () => Promise<void>,
    describe: (error: unknown) => ErrorDescription = describeEntryError,
  ) => {
    const id = entryId(entry.key)
    setFailure((current) => (current?.id === id ? null : current))
    try {
      await action()
    } catch (error) {
      setSelectedId(id)
      setFailure({
        id,
        error:
          error instanceof NotCopiedError
            ? { message: strings.entry.errors.notCopied, detail: error.message }
            : describe(error),
      })
    }
  }

  const run = (entry: Entry, whenRunning: RunningOverride | null = null) => {
    setArmedId(null)
    return attempt(entry, () =>
      onRun({
        entry: entry.key,
        arguments: drafts.get(entryId(entry.key)) ?? null,
        whenRunning,
        title: entryTitle(entry),
      }),
    )
  }

  /** Run, as the row, the details, Enter and a double-click press it: honors Settings → Runs when already running
   * (registry files always focus). Confirm Before Running applies whenever the action starts a run, never when only
   * focusing an existing tab. */
  const requestRun = (entry: Entry) => {
    if (!canRun(entry)) return
    const id = entryId(entry.key)
    const liveRunId = runningRunByEntry.get(id)
    if (liveRunId !== undefined) {
      if (entry.provider === "registry" || alreadyRunning === "focusExisting") {
        setArmedId(null)
        onShowRun(liveRunId)
        return
      }
      if (alreadyRunning === "ask") {
        setArmedId(null)
        setRememberChoice(false)
        setAlreadyRunningPrompt({ entry, runId: liveRunId })
        return
      }
      if (entry.confirm && armedId !== id) {
        setArmedId(id)
        return
      }
      void run(entry, alreadyRunning)
      return
    }
    if (entry.confirm && armedId !== id) {
      setArmedId(id)
      return
    }
    void run(entry, null)
  }

  const answerAlreadyRunning = (choice: RunningOverride) => {
    const prompt = alreadyRunningPrompt
    if (!prompt) return
    setAlreadyRunningPrompt(null)
    if (rememberChoice) void runsSettings.save({ alreadyRunning: choice })
    if (choice === "focusExisting") {
      if (runs.some(({ id }) => id === prompt.runId)) onShowRun(prompt.runId)
      return
    }
    void run(prompt.entry, choice)
  }

  /** Saves one of the entry's settings in its root's config; the list then shows it. */
  const changeSetting = (entry: Entry, setting: EntrySetting) =>
    attempt(entry, () => setEntrySetting(entry.key, setting), describeConfigError)

  const editCommand = (entry: Entry) => {
    if (!entry.command || entry.key.task === null) return
    onEditCommand({
      root: entry.key.root,
      original: entry.key.task,
      draft: {
        name: entry.key.task,
        run: entry.command.run,
        folder: entry.command.folder,
        description: entry.settings.description ?? "",
      },
    })
  }

  /** Copies the text `read` gives, then says so in a toast. */
  const copy = (entry: Entry, read: () => Promise<string>, copied: string) =>
    attempt(entry, async () => {
      const text = await read()
      try {
        await navigator.clipboard.writeText(text)
      } catch (error) {
        throw new NotCopiedError(describeUnexpected(error).detail)
      }
      toast.show({ tone: "success", title: copied })
    })

  const copyCommand = (entry: Entry) =>
    copy(entry, () => entryCommandLine(entry.key, drafts.get(entryId(entry.key)) ?? null), strings.entry.commandCopied)

  const copyPath = (entry: Entry) =>
    copy(
      entry,
      async () => {
        const details = await queryClient.fetchQuery({
          queryKey: [...queryKeys.entryDetails, entryId(entry.key)],
          queryFn: () => entryDetails(entry.key),
        })
        return details.path
      },
      strings.entry.pathCopied,
    )

  const openEditor = (entry: Entry) => attempt(entry, () => openInEditor(entry.key))
  const reveal = (entry: Entry) => attempt(entry, () => revealInFolder(entry.key))

  const menuItems = (entry: Entry): MenuItem[] => [
    // A registry file runs once at a time: a second import would race the first's snapshot.
    ...(!canRun(entry)
      ? []
      : entry.provider === "registry"
        ? [{ label: runLabel(entry), icon: Play, onSelect: () => requestRun(entry) }]
        : [
            { label: strings.entry.run, icon: Play, onSelect: () => requestRun(entry) },
            { label: strings.entry.runAnother, icon: CopyPlus, onSelect: () => void run(entry, "runInNewTab") },
          ]),
    entry.favorite
      ? {
          label: strings.entry.removeFromFavorites,
          icon: StarOff,
          onSelect: () => void changeSetting(entry, { kind: "favorite", value: false }),
        }
      : {
          label: strings.entry.addToFavorites,
          icon: Star,
          onSelect: () => void changeSetting(entry, { kind: "favorite", value: true }),
        },
    {
      label: strings.entry.virtualFolders,
      icon: FolderPlus,
      onSelect: () => setAssigningEntryKey(entry.key),
    },
    {
      label: strings.entry.changeIcon,
      icon: Palette,
      onSelect: () => onChangeEntryIcon(entry),
    },
    ...(currentVirtualFolder &&
    currentVirtualFolder.manualEntries.some((key) => entryId(key) === entryId(entry.key))
      ? [
          {
            label: strings.entry.removeFromVirtualFolder(currentVirtualFolder.name),
            icon: FolderMinus,
            onSelect: () =>
              void attempt(
                entry,
                async () => {
                  await setVirtualFolderEntry(currentVirtualFolder.id, entry.key, false)
                  await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
                },
                describeVirtualFolderError,
              ),
          },
        ]
      : []),
    entry.hidden
      ? {
          label: strings.entry.showAgain,
          icon: Eye,
          onSelect: () => void changeSetting(entry, { kind: "hidden", value: false }),
        }
      : {
          label: strings.entry.hide,
          icon: EyeOff,
          onSelect: () => void changeSetting(entry, { kind: "hidden", value: true }),
        },
    ...(entry.command
      ? [
          { label: strings.entry.editCommand, icon: Terminal, onSelect: () => editCommand(entry) },
          { label: strings.entry.revealInFolder, icon: FolderOpen, onSelect: () => void reveal(entry) },
          { label: strings.entry.copyCommand, icon: ClipboardCopy, onSelect: () => void copyCommand(entry) },
          {
            label: strings.entry.removeCommand,
            icon: Trash2,
            danger: true,
            onSelect: () =>
              void attempt(entry, () => removeCommand(entry.key.root, entry.key.task ?? ""), describeConfigError),
          },
        ]
      : [
          { label: strings.entry.openInEditor, icon: FilePen, onSelect: () => void openEditor(entry) },
          { label: strings.entry.revealInFolder, icon: FolderOpen, onSelect: () => void reveal(entry) },
          { label: strings.entry.copyCommand, icon: ClipboardCopy, onSelect: () => void copyCommand(entry) },
          { label: strings.entry.copyPath, icon: Copy, onSelect: () => void copyPath(entry) },
        ]),
  ]

  /** How many columns the grid currently renders (`1` in List mode). */
  const currentGridColumns = (): number => {
    if (viewMode === "list" || !listRef.current) return 1
    const template = getComputedStyle(listRef.current).gridTemplateColumns.trim()
    if (!template || template === "none") return 1
    return Math.max(1, template.split(/\s+/).length)
  }

  /** The list's keys, from the search field or the list itself: arrows navigate rows or grid columns, Enter runs it,
   * Escape clears the search, then the selection, then goes on to the window, which hides. */
  const onListKeyDown = (event: KeyboardEvent<HTMLElement>, fromSearch: boolean) => {
    const position = selected ? shown.indexOf(selected) : -1
    const columns = currentGridColumns()
    switch (event.key) {
      case "ArrowDown":
        select(shown[position === -1 ? 0 : Math.min(position + columns, shown.length - 1)])
        break
      case "ArrowUp":
        select(shown[position === -1 ? shown.length - 1 : Math.max(position - columns, 0)])
        break
      case "ArrowRight":
        if (fromSearch || viewMode === "list") return
        select(shown[position === -1 ? 0 : Math.min(position + 1, shown.length - 1)])
        break
      case "ArrowLeft":
        if (fromSearch || viewMode === "list") return
        select(shown[position === -1 ? shown.length - 1 : Math.max(position - 1, 0)])
        break
      case "Home":
      case "End":
        // In the search field, they move the cursor.
        if (fromSearch) return
        select(event.key === "Home" ? shown[0] : shown.at(-1))
        break
      case "Enter":
        if (!selected) return
        requestRun(selected)
        break
      case "Escape":
        if (query !== "") onQueryChange("")
        else if (selectedId !== null) setSelectedId(null)
        else return
        break
      default:
        return
    }
    event.preventDefault()
    event.stopPropagation()
  }

  const updateTypeFilters = (next: TypeFilters) => {
    setTypeFilters(next)
    saveTypeFilters(next)
  }

  const clearFilters = () => {
    onQueryChange("")
    updateTypeFilters(EMPTY_TYPE_FILTERS)
  }

  const chooseSort = (next: EntrySort) => {
    setSort(next)
    saveSort(next)
  }

  const chooseViewMode = (next: EntryViewMode) => {
    setViewMode(next)
    saveViewMode(next)
  }

  const viewModeIcons: Record<EntryViewMode, LucideIcon> = {
    list: List,
    cards: Grid2x2,
    tiles: Grid3x3,
  }

  const rescan = async () => {
    setRescanning(true)
    try {
      await rescanRoots()
    } catch {
      // The app logs a root that couldn't be scanned; the list keeps what it had.
    } finally {
      setRescanning(false)
    }
  }

  const activeRow = selectedId !== null && selected ? rowId(selectedId) : undefined

  const actions = (
    <>
      <div className="relative">
        <Search size={14} className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-fg-muted" />
        <TextInput
          ref={searchField}
          type="search"
          aria-label={strings.entries.search}
          placeholder={strings.entries.searchPlaceholder}
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
          onKeyDown={(event) => onListKeyDown(event, true)}
          aria-controls="entry-list"
          aria-activedescendant={activeRow}
          className="h-7 w-60 pl-8 text-xs"
        />
      </div>
      {showTypeFilter && (
        <>
          <TypeFilterDropdown
            options={typeOptions}
            totalCount={matchingSearch.length}
            filters={typeFilters}
            onChange={updateTypeFilters}
          />
          <ActiveTypeChips filters={typeFilters} onChange={updateTypeFilters} />
        </>
      )}
      <ToggleButton label={strings.entries.showHidden} pressed={showHidden} onChange={setShowHidden} />
      {roots.length > 0 && (
        <IconButton label={strings.entries.rescan} icon={RefreshCw} loading={rescanning} onClick={() => void rescan()} />
      )}
    </>
  )

  const sortControl = (
    <div className="flex items-center gap-2">
      <SegmentedControl
        label={strings.entries.viewMode}
        options={entryViewModes.map((value) => ({
          value,
          label: strings.entries.viewModes[value],
          icon: viewModeIcons[value],
          hint: strings.entries.viewModeHints[value],
        }))}
        value={viewMode}
        onChange={chooseViewMode}
      />
      <SegmentedControl
        label={strings.entries.sort}
        options={entrySorts.map((value) => ({
          value,
          label: strings.entries.sorts[value],
          hint: strings.entries.sortHints[value],
        }))}
        value={sort}
        onChange={chooseSort}
      />
      <IconButton
        label={detailsOpen ? strings.details.collapse : strings.details.expand}
        icon={detailsOpen ? PanelRightClose : PanelRightOpen}
        aria-pressed={detailsOpen}
        onClick={onToggleDetails}
      />
    </div>
  )

  return (
    <Page
      title={title}
      actions={roots.length > 0 ? actions : undefined}
      viewControls={roots.length > 0 ? sortControl : undefined}
    >
      {roots.length > 0 && <SetupSteps />}
      {configErrors.map((error) => (
        <div key={error.root} className="mb-3">
          <StatusMessage
            tone="warning"
            message={strings.config.broken(roots.find((root) => root.id === error.root)?.name ?? error.root)}
            detail={strings.config.whereBroken(error.path, error.line, error.message)}
          />
        </div>
      ))}
      {roots.length === 0 ? (
        <EmptyState icon={FolderSearch} title={strings.noRoots.title} body={strings.noRoots.body}>
          <div className="flex flex-col items-center gap-3">
            <Button variant="primary" loading={adding} onClick={onAddFolder}>
              {strings.roots.addFolder}
            </Button>
            {addError && <StatusMessage tone="danger" message={addError.message} detail={addError.detail} />}
          </div>
        </EmptyState>
      ) : shown.length > 0 ? (
        <ul
          ref={listRef}
          id="entry-list"
          data-type-to-search
          role="listbox"
          tabIndex={0}
          aria-label={strings.entries.list}
          aria-activedescendant={activeRow}
          onKeyDown={(event) => onListKeyDown(event, false)}
          className={
            viewMode === "cards"
              ? "grid grid-cols-[repeat(auto-fill,minmax(220px,1fr))] gap-2.5 rounded-md focus-visible:outline-2 focus-visible:outline-accent"
              : viewMode === "tiles"
                ? "grid grid-cols-[repeat(auto-fill,minmax(136px,1fr))] gap-2.5 rounded-md focus-visible:outline-2 focus-visible:outline-accent"
                : "flex flex-col rounded-md focus-visible:outline-2 focus-visible:outline-accent"
          }
        >
          {shown.map((entry) => {
            const id = entryId(entry.key)
            const visual = resolveEntryVisual(entry, index.folderIcons, singleProject)
            const common = {
              id: rowId(id),
              entry,
              visual,
              selected: id === selectedId,
              showRun: showsExistingRun(entry),
              confirming: armedId === id,
              now,
              onSelect: () => setSelectedId(id),
              onRun: () => requestRun(entry),
              onToggleFavorite: () => void changeSetting(entry, { kind: "favorite", value: !entry.favorite }),
              onContextMenu: (event: React.MouseEvent) => {
                event.preventDefault()
                setSelectedId(id)
                setMenu({ entry, at: { x: event.clientX, y: event.clientY } })
              },
            }
            if (viewMode === "cards") {
              return <EntryCard key={id} {...common} showPlace={!singleProject} />
            }
            if (viewMode === "tiles") {
              return <EntryTile key={id} {...common} />
            }
            return <EntryRow key={id} {...common} />
          })}
        </ul>
      ) : (
        <EmptyList
          place={place}
          searching={searching}
          filtered={inPlace.length > 0}
          scanning={index.scanning.length > 0}
          onClearFilters={clearFilters}
          virtualFolder={currentVirtualFolder}
          onEditVirtualFolder={onEditVirtualFolder}
        />
      )}
      {menu && (
        <ContextMenu label={strings.entry.menu} items={menuItems(menu.entry)} at={menu.at} onClose={() => setMenu(null)} />
      )}
      {assigningEntry && (
        <AssignVirtualFoldersDialog
          entry={assigningEntry}
          entryTitle={entryTitle(assigningEntry)}
          folders={virtualFolders}
          onNewFolder={onNewVirtualFolder}
          onClose={() => setAssigningEntryKey(null)}
        />
      )}
      {alreadyRunningPrompt && (
        <Modal
          title={strings.runs.alreadyRunning.title}
          onClose={() => setAlreadyRunningPrompt(null)}
          actions={
            <div className="flex flex-wrap justify-end gap-2">
              <Button variant="ghost" onClick={() => setAlreadyRunningPrompt(null)}>
                {strings.runs.alreadyRunning.cancel}
              </Button>
              <Button variant="secondary" onClick={() => answerAlreadyRunning("runInNewTab")}>
                {strings.runs.alreadyRunning.runInNewTab}
              </Button>
              <Button variant="danger" onClick={() => answerAlreadyRunning("stopAndRestart")}>
                {strings.runs.alreadyRunning.stopAndRestart}
              </Button>
              <Button variant="primary" onClick={() => answerAlreadyRunning("focusExisting")}>
                {strings.runs.alreadyRunning.focusExisting}
              </Button>
            </div>
          }
        >
          <p className="text-sm text-fg-secondary">
            {strings.runs.alreadyRunning.body(entryTitle(alreadyRunningPrompt.entry))}
          </p>
          {alreadyRunningPrompt.entry.confirm && (
            <p className="text-xs text-warning">{strings.runs.alreadyRunning.confirmWarning}</p>
          )}
          <Checkbox
            label={strings.runs.alreadyRunning.remember}
            checked={rememberChoice}
            onChange={setRememberChoice}
          />
        </Modal>
      )}
      {roots.length > 0 && (
        <DetailsDock onClearSelection={() => setSelectedId(null)}>
          {selected && (
            <EntryDetails
              entry={selected}
              visual={resolveEntryVisual(selected, index.folderIcons, singleProject)}
              title={entryTitle(selected)}
              draft={drafts.get(entryId(selected.key))}
              onDraftChange={(text) => setDrafts(new Map(drafts).set(entryId(selected.key), text))}
              showRun={showsExistingRun(selected)}
              confirming={armedId === entryId(selected.key)}
              onRun={() => requestRun(selected)}
              onRunAnother={() => void run(selected, "runInNewTab")}
              onToggleFavorite={() => void changeSetting(selected, { kind: "favorite", value: !selected.favorite })}
              onSetting={(setting) => void changeSetting(selected, setting)}
              onSavePreset={(name, args) =>
                void attempt(selected, () => savePreset(selected.key, { name, args }), describeConfigError)
              }
              onRemovePreset={(name) => void attempt(selected, () => removePreset(selected.key, name), describeConfigError)}
              onEditCommand={() => editCommand(selected)}
              onOpenInEditor={() => void openEditor(selected)}
              onRevealInFolder={() => void reveal(selected)}
              onCopyCommand={() => void copyCommand(selected)}
              onUndoApply={() => void attempt(selected, () => onUndoApply(selected))}
              onChangeIcon={() => onChangeEntryIcon(selected)}
              onResetIcon={() => void attempt(selected, () => setEntryIcon(selected.key, null, null), describeConfigError)}
              virtualFolders={virtualFolders}
              onManageVirtualFolders={() => setAssigningEntryKey(selected.key)}
              failure={failure?.id === entryId(selected.key) ? failure.error : null}
              now={now}
            />
          )}
        </DetailsDock>
      )}
    </Page>
  )
}

interface EmptyListProps {
  place: Place
  searching: boolean
  /** Whether the place has entries, all of them filtered out. */
  filtered: boolean
  scanning: boolean
  onClearFilters: () => void
  virtualFolder: ResolvedVirtualFolder | undefined
  onEditVirtualFolder: (folder: ResolvedVirtualFolder) => void
}

/** Why the list is empty, and what fills it. */
function EmptyList({
  place,
  searching,
  filtered,
  scanning,
  onClearFilters,
  virtualFolder,
  onEditVirtualFolder,
}: EmptyListProps) {
  if (searching || filtered) {
    return (
      <EmptyState icon={SearchX} title={strings.entries.noMatches.title} body={strings.entries.noMatches.body}>
        <Button onClick={onClearFilters}>{strings.entries.noMatches.clear}</Button>
      </EmptyState>
    )
  }
  if (place.kind === "virtualFolder") {
    return (
      <EmptyState icon={Folders} {...strings.entries.emptyVirtualFolder}>
        {virtualFolder && (
          <Button variant="secondary" onClick={() => onEditVirtualFolder(virtualFolder)}>
            {strings.virtualFolders.editFolder}
          </Button>
        )}
      </EmptyState>
    )
  }
  const placeholders: Partial<Record<Place["kind"], { icon: LucideIcon; title: string; body: string }>> = {
    favorites: { icon: Star, ...strings.entries.noFavorites },
    running: { icon: Play, ...strings.entries.nothingRunning },
    recent: { icon: History, ...strings.entries.noRecent },
  }
  const placeholder = placeholders[place.kind]
  if (placeholder) return <EmptyState {...placeholder} />
  if (scanning) return <EmptyState icon={LoaderCircle} {...strings.entries.scanning} />
  return <EmptyState icon={FolderSearch} {...strings.entries.empty} />
}
