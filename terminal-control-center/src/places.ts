import type { Entry } from "./bindings/Entry"
import type { EntryKey } from "./bindings/EntryKey"
import type { ResolvedVirtualFolder } from "./bindings/ResolvedVirtualFolder"
import type { Root } from "./bindings/Root"
import type { RootId } from "./bindings/RootId"
import type { VirtualFolderId } from "./bindings/VirtualFolderId"
import { recentEntries } from "./sort"

/** What the list shows: everything, one of the sidebar's lists, a virtual folder, or a root, a category or a project. */
export type Place =
  | { kind: "all" }
  | { kind: "favorites" }
  | { kind: "running" }
  | { kind: "recent" }
  | { kind: "virtualFolder"; id: VirtualFolderId }
  /** `folders` are the first project folders, from none (the whole root) to the project's full depth. */
  | { kind: "folder"; root: RootId; folders: string[] }

export const ALL_ENTRIES: Place = { kind: "all" }

export function samePlace(a: Place, b: Place): boolean {
  if (a.kind !== b.kind) return false
  if (a.kind === "virtualFolder" && b.kind === "virtualFolder") return a.id === b.id
  if (a.kind === "folder" && b.kind === "folder") {
    return a.root === b.root && a.folders.length === b.folders.length && a.folders.every((folder, index) => folder === b.folders[index])
  }
  return true
}

/** A root, a category or a project in the sidebar's tree. */
export interface FolderNode {
  root: RootId
  folders: string[]
  label: string
  /** How many entries it holds, all levels down. */
  count: number
  children: FolderNode[]
}

const labelCollator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true })

/** The tree of each enabled root, then its categories and projects, as its entries' projects make it. */
export function folderTree(roots: readonly Root[], entries: readonly Entry[]): FolderNode[] {
  return roots
    .filter((root) => root.enabled)
    .map((root) => {
      const node: FolderNode = { root: root.id, folders: [], label: root.name, count: 0, children: [] }
      for (const entry of entries) {
        if (entry.key.root !== root.id) continue
        let current = node
        current.count += 1
        for (const folder of entry.project) {
          let child = current.children.find((candidate) => candidate.label === folder)
          if (!child) {
            child = { root: root.id, folders: [...current.folders, folder], label: folder, count: 0, children: [] }
            current.children.push(child)
          }
          child.count += 1
          current = child
        }
      }
      sortChildren(node)
      return node
    })
}

function sortChildren(node: FolderNode) {
  node.children.sort((a, b) => labelCollator.compare(a.label, b.label))
  node.children.forEach(sortChildren)
}

/** Whether `place` is `node` or lies inside it, so the sidebar opens the node to show it. */
export function placeIsWithin(place: Place, node: FolderNode): boolean {
  return (
    place.kind === "folder" &&
    place.root === node.root &&
    node.folders.length <= place.folders.length &&
    node.folders.every((folder, index) => folder === place.folders[index])
  )
}

/** An entry's identity as one string, to keep entries in sets and maps and as React keys. */
export function entryId(key: EntryKey): string {
  return `${key.root}/${key.path}#${key.task ?? ""}`
}

/** The entries a place holds: Running holds those in `running` (their `entryId`s), Recent the last ones run. */
export function entriesIn(
  place: Place,
  entries: readonly Entry[],
  running: ReadonlySet<string>,
  virtualFolders: readonly ResolvedVirtualFolder[] = [],
): readonly Entry[] {
  switch (place.kind) {
    case "all":
      return entries
    case "favorites":
      return entries.filter((entry) => entry.favorite)
    case "running":
      return entries.filter((entry) => running.has(entryId(entry.key)))
    case "recent":
      return recentEntries(entries)
    case "virtualFolder": {
      const folder = virtualFolders.find((candidate) => candidate.id === place.id)
      if (!folder) return []
      const memberIds = new Set(folder.entries.map(entryId))
      return entries.filter((entry) => memberIds.has(entryId(entry.key)))
    }
    case "folder":
      return entries.filter(
        (entry) => entry.key.root === place.root && place.folders.every((folder, index) => entry.project[index] === folder),
      )
  }
}
