import { describe, expect, it } from "vitest"
import { readViewMode, saveViewMode } from "./viewMode"

function memoryStorage() {
  const map = new Map<string, string>()
  return {
    getItem: (key: string) => map.get(key) ?? null,
    setItem: (key: string, value: string) => {
      map.set(key, value)
    },
  }
}

describe("viewMode", () => {
  it("defaults to list and persists valid modes", () => {
    const storage = memoryStorage()
    expect(readViewMode(storage)).toBe("list")
    saveViewMode("cards", storage)
    expect(readViewMode(storage)).toBe("cards")
    saveViewMode("tiles", storage)
    expect(readViewMode(storage)).toBe("tiles")
  })

  it("falls back to list for unknown stored values", () => {
    const storage = memoryStorage()
    storage.setItem("shirei.viewMode", "grid-invalid")
    expect(readViewMode(storage)).toBe("list")
  })
})
