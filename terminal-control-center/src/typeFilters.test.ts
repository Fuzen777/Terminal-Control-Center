import { describe, expect, it } from "vitest"
import {
  activeTypeFilterCount,
  EMPTY_TYPE_FILTERS,
  flipTypeFilter,
  isTypeFiltered,
  LEGACY_HIDDEN_TYPES_KEY,
  matchesTypeFilter,
  normalizeTypeFilters,
  readTypeFilters,
  removeTypeFilter,
  saveTypeFilters,
  soloTypeFilter,
  toggleTypeFilter,
  TYPE_FILTERS_KEY,
} from "./typeFilters"

function makeStorage(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial))
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => {
      data.set(key, value)
    },
    removeItem: (key: string) => {
      data.delete(key)
    },
  }
}

describe("matchesTypeFilter", () => {
  it("allows every type when unfiltered", () => {
    expect(matchesTypeFilter("powerShell", EMPTY_TYPE_FILTERS)).toBe(true)
    expect(matchesTypeFilter("batch", EMPTY_TYPE_FILTERS)).toBe(true)
    expect(isTypeFiltered(EMPTY_TYPE_FILTERS)).toBe(false)
    expect(activeTypeFilterCount(EMPTY_TYPE_FILTERS)).toBe(0)
  })

  it("narrows to included types and always hides excluded types", () => {
    const includeOnly = { include: ["powerShell", "batch"] as const, exclude: [] as const }
    expect(matchesTypeFilter("powerShell", includeOnly)).toBe(true)
    expect(matchesTypeFilter("npm", includeOnly)).toBe(false)

    const excludeOnly = { include: [] as const, exclude: ["npm"] as const }
    expect(matchesTypeFilter("powerShell", excludeOnly)).toBe(true)
    expect(matchesTypeFilter("npm", excludeOnly)).toBe(false)

    const both = { include: ["powerShell", "npm"] as const, exclude: ["npm"] as const }
    expect(matchesTypeFilter("powerShell", both)).toBe(true)
    expect(matchesTypeFilter("npm", both)).toBe(false)
    expect(matchesTypeFilter("batch", both)).toBe(false)
    expect(isTypeFiltered(both)).toBe(true)
    expect(activeTypeFilterCount(both)).toBe(3)
  })
})

describe("type filter transitions", () => {
  it("toggles unselected → include → off and excluded → off", () => {
    const included = toggleTypeFilter(EMPTY_TYPE_FILTERS, "powerShell")
    expect(included).toEqual({ include: ["powerShell"], exclude: [] })

    const clearedInclude = toggleTypeFilter(included, "powerShell")
    expect(clearedInclude).toEqual(EMPTY_TYPE_FILTERS)

    const clearedExclude = toggleTypeFilter({ include: ["batch"], exclude: ["npm"] }, "npm")
    expect(clearedExclude).toEqual({ include: ["batch"], exclude: [] })
  })

  it("solos a type while preserving other excludes and clearing self from exclude", () => {
    const next = soloTypeFilter({ include: ["powerShell", "batch"], exclude: ["npm", "registry"] }, "npm")
    expect(next).toEqual({ include: ["npm"], exclude: ["registry"] })
  })

  it("flips active filters between include and exclude and ignores unselected types", () => {
    const toExclude = flipTypeFilter({ include: ["powerShell", "batch"], exclude: [] }, "batch")
    expect(toExclude).toEqual({ include: ["powerShell"], exclude: ["batch"] })

    const toInclude = flipTypeFilter(toExclude, "batch")
    expect(toInclude).toEqual({ include: ["powerShell", "batch"], exclude: [] })

    expect(flipTypeFilter(EMPTY_TYPE_FILTERS, "npm")).toEqual(EMPTY_TYPE_FILTERS)
  })

  it("removes a type from both include and exclude", () => {
    expect(removeTypeFilter({ include: ["powerShell"], exclude: ["npm"] }, "powerShell")).toEqual({
      include: [],
      exclude: ["npm"],
    })
    expect(removeTypeFilter({ include: ["powerShell"], exclude: ["npm"] }, "npm")).toEqual({
      include: ["powerShell"],
      exclude: [],
    })
  })
})

describe("normalization and persistence", () => {
  it("deduplicates, drops invalid ids, and removes self-contradictions", () => {
    expect(
      normalizeTypeFilters({
        include: ["powerShell", "powerShell", "unknown", 123],
        exclude: ["powerShell", "npm", "bogus"],
      }),
    ).toEqual({ include: ["powerShell"], exclude: ["npm"] })
  })

  it("round-trips filters through storage", () => {
    const storage = makeStorage()
    const filters = { include: ["powerShell"] as const, exclude: ["npm"] as const }
    saveTypeFilters(filters, storage)
    expect(readTypeFilters(storage)).toEqual(filters)
  })

  it("migrates legacy tcc.hiddenTypes into exclude once", () => {
    const storage = makeStorage({
      [LEGACY_HIDDEN_TYPES_KEY]: JSON.stringify(["npm", "batch", "invalid"]),
    })
    expect(readTypeFilters(storage)).toEqual({ include: [], exclude: ["npm", "batch"] })
    expect(storage.data.has(LEGACY_HIDDEN_TYPES_KEY)).toBe(false)
    expect(JSON.parse(storage.data.get(TYPE_FILTERS_KEY) ?? "{}")).toEqual({
      include: [],
      exclude: ["npm", "batch"],
    })
  })

  it("recovers safely from corrupt JSON", () => {
    const storage = makeStorage({ [TYPE_FILTERS_KEY]: "{not-json" })
    expect(readTypeFilters(storage)).toEqual(EMPTY_TYPE_FILTERS)
  })
})
