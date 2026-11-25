import { describe, expect, it } from "vitest"
import { formatDuration } from "./duration"

describe("formatDuration", () => {
  it("shows seconds under a minute", () => {
    expect(formatDuration(0)).toBe("0 s")
    expect(formatDuration(12_400)).toBe("12 s")
  })

  it("shows minutes and seconds under an hour", () => {
    expect(formatDuration(185_000)).toBe("3:05")
  })

  it("shows hours, minutes and seconds", () => {
    expect(formatDuration(3_723_000)).toBe("1:02:03")
  })
})
