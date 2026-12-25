import { describe, expect, it, vi } from "vitest"

vi.mock("./terminals", () => ({
  restyleTerminals: vi.fn(),
}))

import { resolveTheme } from "./theme"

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
