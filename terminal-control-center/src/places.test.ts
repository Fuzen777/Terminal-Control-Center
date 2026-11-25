import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import type { Root } from "./bindings/Root"
import { entriesIn, folderTree, placeIsWithin } from "./places"

function root(id: string, name: string, enabled = true): Root {
  return { id, path: `C:\\${name}`, name, enabled, projectDepth: 2, configLocation: "inRoot" }
}

function entry(rootId: string, project: string[], name: string): Entry {
  return {
    key: { root: rootId, path: [...project, `${name}.cmd`].join("/"), task: null },
    provider: "batch",
    name,
    project,
    subfolders: [],
    summary: "",
    description: "",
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
    expect(entriesIn({ kind: "folder", root: "a", folders: [] }, entries)).toHaveLength(5)
    expect(entriesIn({ kind: "folder", root: "a", folders: ["Apps"] }, entries)).toHaveLength(3)
    expect(entriesIn({ kind: "folder", root: "a", folders: ["Apps", "Tsundoku"] }, entries).map((found) => found.name)).toEqual([
      "Check",
      "Build",
    ])
    expect(entriesIn({ kind: "favorites" }, entries)).toEqual([])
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
