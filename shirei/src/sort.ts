import type { Entry } from "./bindings/Entry"
import { compareByName } from "./search"

/** The list's orders: by latest run, by number of runs, or by name. */
export type EntrySort = "recent" | "mostUsed" | "name"

export const entrySorts: readonly EntrySort[] = ["recent", "mostUsed", "name"]

/** Latest run first; entries that never ran after the others, by name. */
function compareByRecent(a: Entry, b: Entry): number {
  return (b.lastRun?.startedAt ?? -1) - (a.lastRun?.startedAt ?? -1) || compareByName(a, b)
}

/** Most runs first, then the latest run first, then by name. */
function compareByMostUsed(a: Entry, b: Entry): number {
  return b.runCount - a.runCount || compareByRecent(a, b)
}

/** How the list orders its entries for `sort`. */
export function compareFor(sort: EntrySort): (a: Entry, b: Entry) => number {
  switch (sort) {
    case "recent":
      return compareByRecent
    case "mostUsed":
      return compareByMostUsed
    case "name":
      return compareByName
  }
}

/** How many entries Recent holds. */
export const RECENT_COUNT = 15

/** The entries run lately, latest first, at most `RECENT_COUNT`. */
export function recentEntries(entries: readonly Entry[]): Entry[] {
  return entries
    .filter((entry) => entry.lastRun !== null)
    .sort(compareByRecent)
    .slice(0, RECENT_COUNT)
}

/** Where the list's sort is remembered, per window. */
const SORT_KEY = "shirei.sort"

/** The sort chosen last; Recent until one is chosen. */
export function readSort(): EntrySort {
  try {
    const stored = localStorage.getItem(SORT_KEY)
    return entrySorts.find((sort) => sort === stored) ?? "recent"
  } catch {
    return "recent"
  }
}

export function saveSort(sort: EntrySort) {
  try {
    localStorage.setItem(SORT_KEY, sort)
  } catch {
    // Not remembered: the sort still applies until the window reloads.
  }
}
