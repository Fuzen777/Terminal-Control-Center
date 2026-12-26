import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import type { FolderIcon } from "./bindings/FolderIcon"
import {
  findInheritedFolderIcon,
  formatStoredIcon,
  isSingleProjectContext,
  resolveEntryVisual,
} from "./icons"
import { UNCONFIGURED } from "./testEntries"

function makeEntry(overrides: Partial<Entry> = {}): Entry {
  return {
    ...UNCONFIGURED,
    key: { root: "r1", path: "Apps/Shirei/Scripts/Build.cmd", task: null },
    provider: "batch",
    name: "Build",
    project: ["Apps", "Shirei"],
    subfolders: [],
    summary: "Builds it.",
    description: "Builds it.",
    customIcon: null,
    smartIcon: {
      spec: { kind: "lucide", name: "hammer" },
      color: "blue",
      source: "smartKeyword",
      sourceDetail: "build",
    },
    lastRun: null,
    runCount: 0,
    ...overrides,
  }
}

const folderIcons: FolderIcon[] = [
  {
    root: "r1",
    folders: ["Apps"],
    icon: {
      spec: { kind: "lucide", name: "app-window" },
      color: "blue",
      source: "smartKeyword",
      sourceDetail: "apps",
    },
  },
  {
    root: "r1",
    folders: ["Apps", "Shirei"],
    icon: {
      spec: { kind: "file", root: "r1", path: "Apps/Shirei/source.svg" },
      color: null,
      source: "projectFile",
      sourceDetail: "source.svg",
    },
  },
]

describe("icons", () => {
  it("formats stored icon specs cleanly", () => {
    expect(formatStoredIcon({ kind: "lucide", name: "rocket" })).toBe("lucide:rocket")
    expect(formatStoredIcon({ kind: "emoji", value: "📦" })).toBe("emoji:📦")
    expect(formatStoredIcon({ kind: "file", root: "r1", path: "a\\b.svg" })).toBe("file:a/b.svg")
    expect(formatStoredIcon({ kind: "asset", id: "abc.png" })).toBe("asset:abc.png")
  })

  it("ignores smart-keyword-only ancestor folders for entry inheritance", () => {
    const entry = makeEntry({ project: ["Apps", "Other"] })
    expect(findInheritedFolderIcon(entry, folderIcons)).toBeNull()
  })

  it("resolves Layer 1 override over inheritance and single-project flip", () => {
    const entry = makeEntry({
      customIcon: {
        spec: { kind: "emoji", value: "🚀" },
        color: "rose",
        source: "custom",
        sourceDetail: null,
      },
    })
    const mixed = resolveEntryVisual(entry, folderIcons, false)
    const single = resolveEntryVisual(entry, folderIcons, true)
    expect(mixed.primary.source).toBe("custom")
    expect(mixed.subBadge).toBeNull()
    expect(single.primary.source).toBe("custom")
    expect(single.subBadge).toBeNull()
  })

  it("shows project logo + action sub-badge in mixed views and flips cleanly in single-project views", () => {
    const entry = makeEntry()
    const mixed = resolveEntryVisual(entry, folderIcons, false)
    expect(mixed.primary.source).toBe("projectFile")
    expect(mixed.subBadge?.source).toBe("smartKeyword")

    const single = resolveEntryVisual(entry, folderIcons, true)
    expect(single.primary.source).toBe("smartKeyword")
    expect(single.subBadge).toBeNull()
  })

  it("detects single-project context and disables it during search", () => {
    const entries = [makeEntry(), makeEntry({ name: "Check" })]
    expect(isSingleProjectContext({ kind: "folder", root: "r1", folders: ["Apps", "Shirei"] }, false, entries, folderIcons)).toBe(true)
    expect(isSingleProjectContext({ kind: "folder", root: "r1", folders: ["Apps", "Shirei"] }, true, entries, folderIcons)).toBe(false)
    expect(isSingleProjectContext({ kind: "all" }, false, entries, folderIcons)).toBe(false)
  })
})
