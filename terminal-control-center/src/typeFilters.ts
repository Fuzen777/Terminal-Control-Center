import type { ProviderId } from "./bindings/ProviderId"
import { providerOrder } from "./providers"

/** Active script type filters: `include` narrows to listed types when non-empty; `exclude` always hides listed types. */
export interface TypeFilters {
  include: readonly ProviderId[]
  exclude: readonly ProviderId[]
}

export const EMPTY_TYPE_FILTERS: TypeFilters = { include: [], exclude: [] }

/** Where type filters are persisted across restarts. */
export const TYPE_FILTERS_KEY = "tcc.typeFilters"
/** Legacy storage key holding hidden types before include/exclude support. */
export const LEGACY_HIDDEN_TYPES_KEY = "tcc.hiddenTypes"

const VALID_PROVIDERS: ReadonlySet<string> = new Set(providerOrder)

type StorageReader = Pick<Storage, "getItem" | "setItem" | "removeItem">
type StorageWriter = Pick<Storage, "setItem">

function defaultStorage(): Storage | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage
  } catch {
    return null
  }
}

function validUniqueProviders(raw: unknown, forbidden?: ReadonlySet<ProviderId>): ProviderId[] {
  if (!Array.isArray(raw)) return []
  const seen = new Set<ProviderId>()
  const result: ProviderId[] = []
  for (const item of raw) {
    if (typeof item !== "string" || !VALID_PROVIDERS.has(item)) continue
    const id = item as ProviderId
    if (seen.has(id) || forbidden?.has(id)) continue
    seen.add(id)
    result.push(id)
  }
  return result
}

/** Validates, deduplicates, and removes contradictory entries (preferring `include` if present in both). */
export function normalizeTypeFilters(raw: unknown): TypeFilters {
  if (!raw || typeof raw !== "object") return EMPTY_TYPE_FILTERS
  const record = raw as { include?: unknown; exclude?: unknown }
  const include = validUniqueProviders(record.include)
  const includeSet = new Set(include)
  const exclude = validUniqueProviders(record.exclude, includeSet)
  return { include, exclude }
}

/** Whether any include or exclude type filter is active. */
export function isTypeFiltered(filters: TypeFilters): boolean {
  return filters.include.length > 0 || filters.exclude.length > 0
}

/** Total count of active include and exclude filters (shown in the trigger badge). */
export function activeTypeFilterCount(filters: TypeFilters): number {
  return filters.include.length + filters.exclude.length
}

/** Whether entries of `provider` pass the active type filter. */
export function matchesTypeFilter(provider: ProviderId, filters: TypeFilters): boolean {
  if (filters.exclude.includes(provider)) return false
  if (filters.include.length > 0 && !filters.include.includes(provider)) return false
  return true
}

/** Tri-state left-click toggle: excluded → off, included → off, unselected → include. */
export function toggleTypeFilter(filters: TypeFilters, type: ProviderId): TypeFilters {
  if (filters.exclude.includes(type)) {
    return {
      include: filters.include,
      exclude: filters.exclude.filter((id) => id !== type),
    }
  }
  if (filters.include.includes(type)) {
    return {
      include: filters.include.filter((id) => id !== type),
      exclude: filters.exclude,
    }
  }
  return {
    include: [...filters.include, type],
    exclude: filters.exclude,
  }
}

/** Replaces `include` with just `type`, keeping all other excludes intact (clearing `type` from `exclude`). */
export function soloTypeFilter(filters: TypeFilters, type: ProviderId): TypeFilters {
  return {
    include: [type],
    exclude: filters.exclude.filter((id) => id !== type),
  }
}

/** Removes `type` from both `include` and `exclude`. */
export function removeTypeFilter(filters: TypeFilters, type: ProviderId): TypeFilters {
  return {
    include: filters.include.filter((id) => id !== type),
    exclude: filters.exclude.filter((id) => id !== type),
  }
}

/** Flips an active filter between `include` and `exclude`. Unselected types stay unchanged. */
export function flipTypeFilter(filters: TypeFilters, type: ProviderId): TypeFilters {
  if (filters.include.includes(type)) {
    return {
      include: filters.include.filter((id) => id !== type),
      exclude: [...filters.exclude, type],
    }
  }
  if (filters.exclude.includes(type)) {
    return {
      include: [...filters.include, type],
      exclude: filters.exclude.filter((id) => id !== type),
    }
  }
  return filters
}

/** Reads persisted type filters, migrating legacy `tcc.hiddenTypes` into `exclude` once if present. */
export function readTypeFilters(storage: StorageReader | null = defaultStorage()): TypeFilters {
  if (!storage) return EMPTY_TYPE_FILTERS
  try {
    const raw = storage.getItem(TYPE_FILTERS_KEY)
    if (raw !== null) {
      return normalizeTypeFilters(JSON.parse(raw))
    }
    const legacyRaw = storage.getItem(LEGACY_HIDDEN_TYPES_KEY)
    if (legacyRaw !== null) {
      const legacyParsed: unknown = JSON.parse(legacyRaw)
      const migrated: TypeFilters = {
        include: [],
        exclude: validUniqueProviders(legacyParsed),
      }
      saveTypeFilters(migrated, storage)
      storage.removeItem(LEGACY_HIDDEN_TYPES_KEY)
      return migrated
    }
    return EMPTY_TYPE_FILTERS
  } catch {
    return EMPTY_TYPE_FILTERS
  }
}

/** Saves active type filters to storage. */
export function saveTypeFilters(filters: TypeFilters, storage: StorageWriter | null = defaultStorage()): void {
  if (!storage) return
  try {
    storage.setItem(
      TYPE_FILTERS_KEY,
      JSON.stringify({ include: [...filters.include], exclude: [...filters.exclude] }),
    )
  } catch {
    // Storage unavailable: the filter still works until the window reloads.
  }
}
