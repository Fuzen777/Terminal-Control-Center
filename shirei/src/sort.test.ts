import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import { UNCONFIGURED } from "./testEntries"
import { RECENT_COUNT, compareFor, recentEntries } from "./sort"

function entry(name: string, lastStarted: number | null, runCount: number): Entry {
  return {
    ...UNCONFIGURED,
    key: { root: "a", path: `${name}.cmd`, task: null },
    provider: "batch",
    name,
    project: [],
    subfolders: [],
    summary: "",
    description: "",
    lastRun:
      lastStarted === null
        ? null
        : { startedAt: lastStarted, durationMs: 1000, outcome: "succeeded", exitCode: 0, arguments: "" },
    runCount,
  }
}

const deploy = entry("Deploy", 3_000, 1)
const check = entry("Check", 2_000, 5)
const build = entry("Build", 1_000, 5)
const zebra = entry("Zebra", null, 0)
const alpha = entry("Alpha", null, 0)
const all = [zebra, build, alpha, check, deploy]

const names = (entries: Entry[]) => entries.map((found) => found.name)

describe("compareFor", () => {
  it("puts the latest run first and never-run entries last, by name", () => {
    expect(names([...all].sort(compareFor("recent")))).toEqual(["Deploy", "Check", "Build", "Alpha", "Zebra"])
  })

  it("puts the most runs first, ties by latest run", () => {
    expect(names([...all].sort(compareFor("mostUsed")))).toEqual(["Check", "Build", "Deploy", "Alpha", "Zebra"])
  })

  it("sorts by name", () => {
    expect(names([...all].sort(compareFor("name")))).toEqual(["Alpha", "Build", "Check", "Deploy", "Zebra"])
  })
})

describe("recentEntries", () => {
  it("keeps the entries that ran, latest first", () => {
    expect(names(recentEntries(all))).toEqual(["Deploy", "Check", "Build"])
  })

  it(`keeps at most ${RECENT_COUNT}`, () => {
    const many = Array.from({ length: RECENT_COUNT + 5 }, (_, index) => entry(`E${index}`, index, 1))
    const recent = recentEntries(many)
    expect(recent).toHaveLength(RECENT_COUNT)
    expect(recent[0].name).toBe(`E${RECENT_COUNT + 4}`)
  })
})
