import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import type { ResolvedVirtualFolder } from "./bindings/ResolvedVirtualFolder"
import { UNCONFIGURED } from "./testEntries"
import type { Root } from "./bindings/Root"
import { entriesIn, entryId, folderTree, placeIsWithin, samePlace } from "./places"

function root(id: string, name: string, enabled = true): Root {
  return { id, path: `C:\\${name}`, name, enabled, projectDepth: 2, configLocation: "inRoot" }
}

function entry(rootId: string, project: string[], name: string): Entry {
  return {
    ...UNCONFIGURED,
    key: { root: rootId, path: [...project, `${name}.cmd`].join("/"), task: null },
    provider: "batch",
    name,
    project,
    subfolders: [],
    summary: "",
    description: "",
    lastRun: null,
    runCount: 0,
  }
}

const roots = [root("a", "Coding"), root("b", "Off", false)]
const entries = [
  entry("a", ["Apps", "Tsundoku"], "Check"),
  entry("a", ["Apps", "Tsundoku"], "Build"),
  entry("a", ["Apps", "Kotodama"], "release"),
  entry("a", ["Game Mods", "Enshrouded"], "Build"),
  entry("a", [], "Loose"),
]

describe("folderTree", () => {
  it("nests each enabled root's categories and projects, sorted, with counts", () => {
    const [coding, ...others] = folderTree(roots, entries)
    expect(others).toEqual([])
    expect(coding.count).toBe(5)
    expect(coding.children.map((node) => [node.label, node.count])).toEqual([
      ["Apps", 3],
      ["Game Mods", 1],
    ])
    expect(coding.children[0].children.map((node) => [node.label, node.folders])).toEqual([
      ["Kotodama", ["Apps", "Kotodama"]],
      ["Tsundoku", ["Apps", "Tsundoku"]],
    ])
  })
})

describe("entriesIn", () => {
  it("narrows to a root, a category or a project", () => {
    const none = new Set<string>()
    expect(entriesIn({ kind: "folder", root: "a", folders: [] }, entries, none)).toHaveLength(5)
    expect(entriesIn({ kind: "folder", root: "a", folders: ["Apps"] }, entries, none)).toHaveLength(3)
    expect(entriesIn({ kind: "folder", root: "a", folders: ["Apps", "Tsundoku"] }, entries, none).map((found) => found.name)).toEqual([
      "Check",
      "Build",
    ])
    expect(entriesIn({ kind: "favorites" }, entries, none)).toEqual([])
    const starred = { ...entries[1], favorite: true }
    expect(entriesIn({ kind: "favorites" }, [entries[0], starred], none)).toEqual([starred])
  })

  it("holds the running entries in Running, and those that ran in Recent", () => {
    const [check, , release] = entries
    const running = new Set([entryId(release.key)])
    expect(entriesIn({ kind: "running" }, entries, running)).toEqual([release])
    const lastRun = { startedAt: 1, durationMs: 1, outcome: "failed" as const, exitCode: 1, arguments: "" }
    const ran = { ...check, lastRun, runCount: 1 }
    expect(entriesIn({ kind: "recent" }, [ran, ...entries.slice(1)], running)).toEqual([ran])
  })

  it("narrows to a virtual folder across roots and omits unknown folders", () => {
    const otherRootEntry = entry("c", ["Tools"], "Deploy")
    const all = [...entries, otherRootEntry]
    const folders: ResolvedVirtualFolder[] = [
      {
        id: "vf000001",
        name: "Release Tools",
        rules: [],
        manualEntries: [entries[2].key, otherRootEntry.key],
        ruleEntries: [],
        entries: [entries[2].key, otherRootEntry.key],
        icon: null,
      },
    ]
    const none = new Set<string>()
    expect(entriesIn({ kind: "virtualFolder", id: "vf000001" }, all, none, folders)).toEqual([entries[2], otherRootEntry])
    expect(entriesIn({ kind: "virtualFolder", id: "missing" }, all, none, folders)).toEqual([])
    expect(samePlace({ kind: "virtualFolder", id: "vf000001" }, { kind: "virtualFolder", id: "vf000001" })).toBe(true)
    expect(samePlace({ kind: "virtualFolder", id: "vf000001" }, { kind: "virtualFolder", id: "vf000002" })).toBe(false)
    expect(samePlace({ kind: "virtualFolder", id: "vf000001" }, { kind: "favorites" })).toBe(false)
  })
})

describe("placeIsWithin", () => {
  it("is true for the node and what lies inside it", () => {
    const [coding] = folderTree(roots, entries)
    const apps = coding.children[0]
    expect(placeIsWithin({ kind: "folder", root: "a", folders: ["Apps", "Tsundoku"] }, apps)).toBe(true)
    expect(placeIsWithin({ kind: "folder", root: "a", folders: ["Apps"] }, apps)).toBe(true)
    expect(placeIsWithin({ kind: "folder", root: "a", folders: ["Game Mods"] }, apps)).toBe(false)
    expect(placeIsWithin({ kind: "all" }, coding)).toBe(false)
  })
})
