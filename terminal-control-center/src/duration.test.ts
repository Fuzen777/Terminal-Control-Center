import { describe, expect, it } from "vitest"
import { formatDuration, formatTimeAgo } from "./duration"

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

describe("formatTimeAgo", () => {
  const now = 1_795_600_800_000
  const minute = 60_000

  it("says just now under a minute, then minutes", () => {
    expect(formatTimeAgo(now - 59_000, now)).toBe("Just now")
    expect(formatTimeAgo(now - 3 * minute, now)).toBe("3 min ago")
  })

  it("says hours under a day, then days", () => {
    expect(formatTimeAgo(now - 125 * minute, now)).toBe("2 h ago")
    expect(formatTimeAgo(now - 30 * 60 * minute, now)).toBe("Yesterday")
    expect(formatTimeAgo(now - 4 * 24 * 60 * minute, now)).toBe("4 days ago")
  })

  it("treats a time ahead of the clock as now", () => {
    expect(formatTimeAgo(now + minute, now)).toBe("Just now")
  })
})
