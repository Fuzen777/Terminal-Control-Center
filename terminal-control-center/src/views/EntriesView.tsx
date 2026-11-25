import { useMemo, useState } from "react"
import { FolderSearch, History, LoaderCircle, Play, RefreshCw, Search, SearchX, Star, type LucideIcon } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import type { IndexSnapshot } from "../bindings/IndexSnapshot"
import type { ProviderId } from "../bindings/ProviderId"
import type { Root } from "../bindings/Root"
import { rescanRoots } from "../api"
import { Button } from "../components/Button"
import { EmptyState } from "../components/EmptyState"
import { EntryRow } from "../components/EntryRow"
import { IconButton } from "../components/IconButton"
import { Page } from "../components/Page"
import { StatusMessage } from "../components/StatusMessage"
import { ToggleGroup } from "../components/SegmentedControl"
import { TextInput } from "../components/Field"
import type { ErrorDescription } from "../errors"
import { entriesIn, type Place } from "../places"
import { providerLabel, providerOrder } from "../providers"
import { searchEntries } from "../search"
import { strings } from "../strings"

/** Where the types the user filtered out are remembered, per window. */
const HIDDEN_TYPES_KEY = "tcc.hiddenTypes"

function readHiddenTypes(): Set<ProviderId> {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(HIDDEN_TYPES_KEY) ?? "[]")
    return new Set(Array.isArray(stored) ? (stored as ProviderId[]) : [])
  } catch {
    return new Set()
  }
}

function saveHiddenTypes(hidden: ReadonlySet<ProviderId>) {
  try {
    localStorage.setItem(HIDDEN_TYPES_KEY, JSON.stringify([...hidden]))
  } catch {
    // Not remembered: the filters still work until the window reloads.
  }
}

interface EntriesViewProps {
  roots: readonly Root[]
  index: IndexSnapshot
  place: Place
  /** The list's title: where it is, or Search Results. */
  title: string
  query: string
  onQueryChange: (query: string) => void
  onAddFolder: () => void
  adding: boolean
  addError: ErrorDescription | null
}

/** The list of entries: a place's, or every root's matching the search, by name or by best match. */
export function EntriesView({ roots, index, place, title, query, onQueryChange, onAddFolder, adding, addError }: EntriesViewProps) {
  const [hiddenTypes, setHiddenTypes] = useState(readHiddenTypes)
  const [rescanning, setRescanning] = useState(false)
  const searching = query.trim() !== ""

  // Every type any entry has, so a filter doesn't vanish when the place changes.
  const types = useMemo(() => {
    const present = new Set(index.entries.map((entry) => entry.provider))
    return providerOrder.filter((type) => present.has(type))
  }, [index.entries])

  const inPlace = useMemo(() => (searching ? index.entries : entriesIn(place, index.entries)), [searching, index.entries, place])
  const shown = useMemo(
    () => searchEntries(inPlace, query).filter((entry: Entry) => !hiddenTypes.has(entry.provider)),
    [inPlace, query, hiddenTypes],
  )

  const setTypeShown = (type: ProviderId, visible: boolean) => {
    const next = new Set(hiddenTypes)
    if (visible) next.delete(type)
    else next.add(type)
    setHiddenTypes(next)
    saveHiddenTypes(next)
  }

  const clearFilters = () => {
    onQueryChange("")
    setHiddenTypes(new Set())
    saveHiddenTypes(new Set())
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

  const actions = (
    <>
      <div className="relative">
        <Search size={14} className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-fg-muted" />
        <TextInput
          type="search"
          aria-label={strings.entries.search}
          placeholder={strings.entries.searchPlaceholder}
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape" && query !== "") {
              event.stopPropagation()
              onQueryChange("")
            }
          }}
          className="h-7 w-60 pl-8 text-xs"
        />
      </div>
      {types.length > 1 && (
        <ToggleGroup
          label={strings.entries.types}
          options={types.map((type) => ({
            value: type,
            label: providerLabel(type),
            hint: strings.entries.showType(providerLabel(type)),
          }))}
          pressed={new Set(types.filter((type) => !hiddenTypes.has(type)))}
          onChange={setTypeShown}
        />
      )}
      {roots.length > 0 && (
        <IconButton label={strings.entries.rescan} icon={RefreshCw} loading={rescanning} onClick={() => void rescan()} />
      )}
    </>
  )

  return (
    <Page title={title} actions={roots.length > 0 ? actions : undefined}>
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
        <ul aria-label={strings.entries.list} className="flex flex-col">
          {shown.map((entry) => (
            <EntryRow key={`${entry.key.root}/${entry.key.path}#${entry.key.task ?? ""}`} entry={entry} />
          ))}
        </ul>
      ) : (
        <EmptyList
          place={place}
          searching={searching}
          filtered={inPlace.length > 0}
          scanning={index.scanning.length > 0}
          onClearFilters={clearFilters}
        />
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
}

/** Why the list is empty, and what fills it. */
function EmptyList({ place, searching, filtered, scanning, onClearFilters }: EmptyListProps) {
  if (searching || filtered) {
    return (
      <EmptyState icon={SearchX} title={strings.entries.noMatches.title} body={strings.entries.noMatches.body}>
        <Button onClick={onClearFilters}>{strings.entries.noMatches.clear}</Button>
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
