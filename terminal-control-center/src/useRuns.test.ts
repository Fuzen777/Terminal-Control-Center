import { describe, expect, it, vi } from "vitest"
import type { RunInfo } from "./bindings/RunInfo"

vi.mock("./terminals", () => ({
  disposeTerminal: vi.fn(),
  reattachTerminal: vi.fn(),
}))

import { nextActiveRunAfterClose, withRun } from "./useRuns"

function makeRun(id: number, state: RunInfo["state"] = "succeeded"): RunInfo {
  return {
    id,
    title: `Run ${id}`,
    entry: null,
    arguments: "",
    state,
    startedAt: 0,
    endedAt: state === "running" ? null : 1000,
    exitCode: state === "succeeded" ? 0 : null,
    elevated: false,
    ongoing: false,
  }
}

describe("withRun", () => {
  it("appends a new run and replaces an existing run in place", () => {
    const initial = [makeRun(1, "running"), makeRun(2, "running")]
    const appended = withRun(initial, makeRun(3, "running"))
    expect(appended.map((run) => run.id)).toEqual([1, 2, 3])

    const replaced = withRun(appended, makeRun(2, "succeeded"))
    expect(replaced.map((run) => run.id)).toEqual([1, 2, 3])
    expect(replaced[1]?.state).toBe("succeeded")
  })
})

describe("nextActiveRunAfterClose", () => {
  const runs = [makeRun(1), makeRun(2), makeRun(3)]

  it("keeps the active tab when closing an unselected tab", () => {
    expect(nextActiveRunAfterClose(runs, 2, 1)).toBe(2)
  })

  it("selects the next tab when closing an active middle tab", () => {
    expect(nextActiveRunAfterClose(runs, 2, 2)).toBe(3)
  })

  it("selects the previous tab when closing the last active tab", () => {
    expect(nextActiveRunAfterClose(runs, 3, 3)).toBe(2)
  })

  it("returns null when closing the only tab", () => {
    expect(nextActiveRunAfterClose([makeRun(1)], 1, 1)).toBeNull()
  })
})
