import { describe, expect, it, vi } from "vitest"

vi.mock("./terminals", () => ({
  restyleTerminals: vi.fn(),
}))

import { effectiveWindowBackdrop, resolveTheme } from "./theme"

const WIN_11 = { supportsMicaBackdrop: true, supportsAcrylicBackdrop: true }
const WIN_10 = { supportsMicaBackdrop: false, supportsAcrylicBackdrop: true }
const LEGACY = { supportsMicaBackdrop: false, supportsAcrylicBackdrop: false }

describe("resolveTheme", () => {
  it("keeps explicit light or dark choices regardless of system theme", () => {
    expect(resolveTheme("light", "dark", true)).toBe("light")
    expect(resolveTheme("light", "light", false)).toBe("light")
    expect(resolveTheme("dark", "light", false)).toBe("dark")
    expect(resolveTheme("dark", "dark", true)).toBe("dark")
  })

  it("prefers the Rust-reported system theme over a stale media query under Auto", () => {
    expect(resolveTheme("auto", "light", true)).toBe("light")
    expect(resolveTheme("auto", "dark", false)).toBe("dark")
    expect(resolveTheme(undefined, "light", true)).toBe("light")
    expect(resolveTheme(undefined, "dark", false)).toBe("dark")
  })

  it("falls back to prefers-color-scheme when no system theme is available", () => {
    expect(resolveTheme("auto", undefined, true)).toBe("dark")
    expect(resolveTheme("auto", undefined, false)).toBe("light")
    expect(resolveTheme("auto", "", true)).toBe("dark")
    expect(resolveTheme("auto", "", false)).toBe("light")
  })
})

describe("effectiveWindowBackdrop", () => {
  it("honors Mica, Acrylic, and Solid on Windows 11", () => {
    expect(effectiveWindowBackdrop("mica", WIN_11)).toBe("mica")
    expect(effectiveWindowBackdrop("acrylic", WIN_11)).toBe("acrylic")
    expect(effectiveWindowBackdrop("solid", WIN_11)).toBe("solid")
  })

  it("falls back from Mica to Solid on Windows 10 while keeping Acrylic", () => {
    expect(effectiveWindowBackdrop("mica", WIN_10)).toBe("solid")
    expect(effectiveWindowBackdrop("acrylic", WIN_10)).toBe("acrylic")
    expect(effectiveWindowBackdrop("solid", WIN_10)).toBe("solid")
  })

  it("falls back to Solid when neither effect is supported and keeps requested when support is unknown", () => {
    expect(effectiveWindowBackdrop("mica", LEGACY)).toBe("solid")
    expect(effectiveWindowBackdrop("acrylic", LEGACY)).toBe("solid")
    expect(effectiveWindowBackdrop("mica", undefined)).toBe("mica")
    expect(effectiveWindowBackdrop("acrylic", undefined)).toBe("acrylic")
  })
})
