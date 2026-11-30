import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import { UNCONFIGURED } from "./testEntries"
import { searchEntries } from "./search"

function entry(path: string, name: string, project: string[], description = "", subfolders: string[] = []): Entry {
  return {
    ...UNCONFIGURED,
    key: { root: "0123abcd", path, task: null },
    provider: "batch",
    name,
    project,
    subfolders,
    summary: description,
    description,
    lastRun: null,
    runCount: 0,
  }
}

const check = entry("Apps/Tsundoku/Scripts/Check.cmd", "Check", ["Apps", "Tsundoku"], "Checks the Rust code's formatting.")
const tsundokuBuild = entry("Apps/Tsundoku/Scripts/Build.cmd", "Build", ["Apps", "Tsundoku"], "Builds the release.")
const grimoireBuild = entry(
  "Game Mods/Enshrouded/My Mods/Grimoire/Scripts/Build.ps1",
  "Build",
  ["Game Mods", "Enshrouded"],
  "Packs the mod.",
  ["My Mods", "Grimoire"],
)
const checkout = entry("Tools/Git/checkout-all.ps1", "checkout-all", ["Tools", "Git"])
const releaseNotes = entry("Apps/Kotodama/release.ps1", "release", ["Apps", "Kotodama"], "Writes what to check before a release.")
const all = [check, tsundokuBuild, grimoireBuild, checkout, releaseNotes]

const names = (entries: Entry[]) => entries.map((found) => `${[...found.project, ...found.subfolders].join(" › ")} › ${found.name}`)

describe("searchEntries", () => {
  it("finds an entry by words from its project and its name", () => {
    expect(names(searchEntries(all, "tsun check"))).toEqual(["Apps › Tsundoku › Check"])
  })

  it("keeps every entry, by name, for an empty query", () => {
    expect(searchEntries(all, "  ")).toHaveLength(all.length)
    expect(searchEntries(all, "")[0]).toBe(tsundokuBuild)
  })

  it("ranks a name start before a name, a project, a description and a path", () => {
    expect(names(searchEntries(all, "check"))).toEqual([
      "Apps › Tsundoku › Check",
      "Tools › Git › checkout-all",
      "Apps › Kotodama › release",
    ])
    expect(names(searchEntries(all, "out"))).toEqual(["Tools › Git › checkout-all"])
  })

  it("tells the many Build scripts apart by their folders", () => {
    expect(names(searchEntries(all, "grimoire"))).toEqual(["Game Mods › Enshrouded › My Mods › Grimoire › Build"])
    expect(names(searchEntries(all, "build"))).toEqual([
      "Apps › Tsundoku › Build",
      "Game Mods › Enshrouded › My Mods › Grimoire › Build",
    ])
  })

  it("matches the path and ignores case", () => {
    expect(searchEntries(all, "SCRIPTS/CHECK")).toEqual([check])
  })

  it("needs every word", () => {
    expect(searchEntries(all, "check grimoire")).toEqual([])
  })

  it("orders equal matches by the list's sort", () => {
    const byPathLength = (a: Entry, b: Entry) => b.key.path.length - a.key.path.length
    expect(names(searchEntries(all, "build", byPathLength))).toEqual([
      "Game Mods › Enshrouded › My Mods › Grimoire › Build",
      "Apps › Tsundoku › Build",
    ])
  })
})
