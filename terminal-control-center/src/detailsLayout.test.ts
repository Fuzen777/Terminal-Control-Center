import { describe, expect, it } from "vitest"
import {
  clampDetailsWidth,
  DEFAULT_DETAILS_LAYOUT,
  DEFAULT_DETAILS_WIDTH,
  DETAILS_LAYOUT_KEY,
  DETAILS_OVERLAY_BREAKPOINT,
  MAXIMUM_DETAILS_WIDTH,
  MINIMUM_DETAILS_WIDTH,
  MINIMUM_MAIN_WIDTH,
  readDetailsLayout,
  resolveDetailsGeometry,
  saveDetailsLayout,
} from "./detailsLayout"

function makeStorage(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial))
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => {
      data.set(key, value)
    },
  }
}

describe("resolveDetailsGeometry", () => {
  it("stays docked on wide containers even with nothing selected", () => {
    const geometry = resolveDetailsGeometry(1100, DEFAULT_DETAILS_LAYOUT, false)
    expect(geometry.mode).toBe("docked")
    expect(geometry.shown).toBe(true)
    expect(geometry.width).toBe(DEFAULT_DETAILS_WIDTH)
  })

  it("hides when collapsed in docked mode", () => {
    const geometry = resolveDetailsGeometry(1100, { width: 400, collapsed: true }, true)
    expect(geometry.mode).toBe("docked")
    expect(geometry.shown).toBe(false)
  })

  it("keeps unmeasured containers docked with a clamped width", () => {
    const geometry = resolveDetailsGeometry(0, { width: 900, collapsed: false }, false)
    expect(geometry.mode).toBe("docked")
    expect(geometry.shown).toBe(true)
    expect(geometry.width).toBe(MAXIMUM_DETAILS_WIDTH)
  })

  it("switches to overlay below the breakpoint and only shows when an entry is selected", () => {
    const unselected = resolveDetailsGeometry(DETAILS_OVERLAY_BREAKPOINT - 1, DEFAULT_DETAILS_LAYOUT, false)
    expect(unselected.mode).toBe("overlay")
    expect(unselected.shown).toBe(false)

    const selected = resolveDetailsGeometry(600, { width: 600, collapsed: false }, true)
    expect(selected.mode).toBe("overlay")
    expect(selected.shown).toBe(true)
    expect(selected.width).toBe(552)

    const collapsed = resolveDetailsGeometry(600, { width: 380, collapsed: true }, true)
    expect(collapsed.mode).toBe("overlay")
    expect(collapsed.shown).toBe(false)
  })
})

describe("clampDetailsWidth", () => {
  it("clamps to minimum, maximum, and remaining main width in docked mode", () => {
    expect(clampDetailsWidth(120, 1200, "docked")).toBe(MINIMUM_DETAILS_WIDTH)
    expect(clampDetailsWidth(900, 1400, "docked")).toBe(MAXIMUM_DETAILS_WIDTH)
    expect(clampDetailsWidth(600, 820, "docked")).toBe(820 - MINIMUM_MAIN_WIDTH)
    expect(clampDetailsWidth(Number.NaN, 1200, "docked")).toBe(DEFAULT_DETAILS_WIDTH)
  })

  it("never exceeds tiny overlay container widths", () => {
    expect(clampDetailsWidth(400, 240, "overlay")).toBe(240)
    expect(clampDetailsWidth(100, 240, "overlay")).toBe(240)
    expect(clampDetailsWidth(400, 500, "overlay")).toBe(400)
  })
})

describe("readDetailsLayout and saveDetailsLayout", () => {
  it("returns defaults when storage is empty or malformed", () => {
    expect(readDetailsLayout(makeStorage())).toEqual(DEFAULT_DETAILS_LAYOUT)
    expect(readDetailsLayout(makeStorage({ [DETAILS_LAYOUT_KEY]: "{bad" }))).toEqual(DEFAULT_DETAILS_LAYOUT)
    expect(readDetailsLayout(makeStorage({ [DETAILS_LAYOUT_KEY]: "null" }))).toEqual(DEFAULT_DETAILS_LAYOUT)
  })

  it("round-trips valid settings and normalizes partial or out-of-range values", () => {
    const storage = makeStorage()
    saveDetailsLayout({ width: 440, collapsed: true }, storage)
    expect(readDetailsLayout(storage)).toEqual({ width: 440, collapsed: true })

    expect(
      readDetailsLayout(makeStorage({ [DETAILS_LAYOUT_KEY]: JSON.stringify({ width: 1200 }) })),
    ).toEqual({ width: MAXIMUM_DETAILS_WIDTH, collapsed: false })
    expect(
      readDetailsLayout(makeStorage({ [DETAILS_LAYOUT_KEY]: JSON.stringify({ width: 50, collapsed: "yes" }) })),
    ).toEqual({ width: MINIMUM_DETAILS_WIDTH, collapsed: false })
  })
})
