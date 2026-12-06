import type { Entry } from "./bindings/Entry"
import { strings } from "./strings"

/** The folders shown before an entry's name: its project, then its subfolders (`Apps › Kotodama`). */
export function entryPlace(entry: Entry): string[] {
  return [...entry.project, ...entry.subfolders]
}

/** An entry's name line, which titles its tab, its details and its toasts: "Apps › Tsundoku › Check". */
export function entryTitle(entry: Entry): string {
  return [...entryPlace(entry), entry.name].join(strings.places.separator)
}

const nameCollator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true })

/** By name, then by where the entry sits, then by its path and task, so the order never changes between reads. */
export function compareByName(a: Entry, b: Entry): number {
  return (
    nameCollator.compare(a.name, b.name) ||
    nameCollator.compare(entryPlace(a).join("/"), entryPlace(b).join("/")) ||
    nameCollator.compare(a.key.path, b.key.path) ||
    nameCollator.compare(a.key.task ?? "", b.key.task ?? "")
  )
}

/** Where the query's first word was found, best first. */
const MatchRank = { NameStart: 0, Name: 1, Place: 2, Description: 3, Path: 4 } as const
type MatchRank = (typeof MatchRank)[keyof typeof MatchRank]

/** The entry's text a word can be found in, lower-cased, in rank order. */
function searchableFields(entry: Entry): [string, string, string, string] {
  return [
    entry.name.toLocaleLowerCase(),
    entryPlace(entry).join(" ").toLocaleLowerCase(),
    entry.description.toLocaleLowerCase(),
    entry.key.path.toLocaleLowerCase(),
  ]
}

/** How well `word` matches, or null when it's in none of the entry's text. */
function rankOf(word: string, [name, place, description, path]: ReturnType<typeof searchableFields>): MatchRank | null {
  if (name.startsWith(word)) return MatchRank.NameStart
  if (name.includes(word)) return MatchRank.Name
  if (place.includes(word)) return MatchRank.Place
  if (description.includes(word)) return MatchRank.Description
  if (path.includes(word)) return MatchRank.Path
  return null
}

/**
 * The entries matching `query`, best first. The query splits on spaces and every word must be found, without regard
 * to case, in the name, the project and subfolders, the description or the path. Results rank by where the first word
 * was found (name start, name, project, description, path), then by `compare` (the list's sort). An empty query keeps
 * every entry, in that order.
 */
export function searchEntries(
  entries: readonly Entry[],
  query: string,
  compare: (a: Entry, b: Entry) => number = compareByName,
): Entry[] {
  const words = query.toLocaleLowerCase().split(/\s+/).filter(Boolean)
  if (words.length === 0) return [...entries].sort(compare)
  const ranked: { entry: Entry; rank: MatchRank }[] = []
  for (const entry of entries) {
    const fields = searchableFields(entry)
    const [firstRank, ...otherRanks] = words.map((word) => rankOf(word, fields))
    if (firstRank === null || firstRank === undefined || otherRanks.includes(null)) continue
    ranked.push({ entry, rank: firstRank })
  }
  ranked.sort((a, b) => a.rank - b.rank || compare(a.entry, b.entry))
  return ranked.map(({ entry }) => entry)
}
