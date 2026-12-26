import { describe, expect, it } from "vitest"
import {
  findWebLinksOnLine,
  isSafeExternalUrl,
  parseSafeExternalUrl,
  trimTrailingUrlPunctuation,
  type TerminalBufferView,
  type TerminalCellView,
  type TerminalLineView,
} from "./terminalLinks"

interface MockCellSpec {
  chars: string
  width: number
}

function makeCell(chars: string, width = 1): TerminalCellView {
  return {
    getChars: () => chars,
    getWidth: () => width,
  }
}

function makeTextLine(text: string, isWrapped = false): TerminalLineView {
  const cells = Array.from(text, (char) => makeCell(char, 1))
  return {
    isWrapped,
    length: cells.length,
    getCell: (column) => cells[column],
  }
}

function makeCellLine(specs: MockCellSpec[], isWrapped = false): TerminalLineView {
  const cells = specs.map((spec) => makeCell(spec.chars, spec.width))
  return {
    isWrapped,
    length: cells.length,
    getCell: (column) => cells[column],
  }
}

function makeBuffer(lines: TerminalLineView[]): TerminalBufferView {
  return {
    length: lines.length,
    getLine: (index) => lines[index],
  }
}

describe("parseSafeExternalUrl and isSafeExternalUrl", () => {
  it("allows http, https, and mailto URLs", () => {
    expect(parseSafeExternalUrl("https://example.com/path?a=1#b")).toBe("https://example.com/path?a=1#b")
    expect(parseSafeExternalUrl("  http://localhost:1420/  ")).toBe("http://localhost:1420/")
    expect(parseSafeExternalUrl("mailto:dev@example.com")).toBe("mailto:dev@example.com")
    expect(parseSafeExternalUrl("mailto:?subject=Hello")).toBe("mailto:?subject=Hello")
    expect(isSafeExternalUrl("https://example.com")).toBe(true)
  })

  it("rejects unsafe schemes, control characters, and malformed URLs", () => {
    expect(parseSafeExternalUrl("javascript:alert(1)")).toBeNull()
    expect(parseSafeExternalUrl("file:///C:/Windows/System32/cmd.exe")).toBeNull()
    expect(parseSafeExternalUrl("data:text/html,hi")).toBeNull()
    expect(parseSafeExternalUrl("vbscript:msgbox(1)")).toBeNull()
    expect(parseSafeExternalUrl("ftp://example.com/file")).toBeNull()
    expect(parseSafeExternalUrl("https://example.com/\nfoo")).toBeNull()
    expect(parseSafeExternalUrl("https://example.com/\u0007")).toBeNull()
    expect(parseSafeExternalUrl("https://.")).toBeNull()
    expect(parseSafeExternalUrl("mailto:")).toBeNull()
    expect(isSafeExternalUrl("javascript:void(0)")).toBe(false)
  })
})

describe("trimTrailingUrlPunctuation", () => {
  it("trims trailing prose punctuation and smart quotes", () => {
    expect(trimTrailingUrlPunctuation("https://example.com.")).toBe("https://example.com")
    expect(trimTrailingUrlPunctuation("https://example.com/docs.,;:!?")).toBe("https://example.com/docs")
    expect(trimTrailingUrlPunctuation("https://example.com\u2019\u201d>")).toBe("https://example.com")
    expect(trimTrailingUrlPunctuation("http://localhost:8080/")).toBe("http://localhost:8080/")
  })

  it("preserves balanced parentheses and brackets while stripping unbalanced ones", () => {
    expect(trimTrailingUrlPunctuation("https://en.wikipedia.org/wiki/Rust_(programming_language)")).toBe(
      "https://en.wikipedia.org/wiki/Rust_(programming_language)",
    )
    expect(trimTrailingUrlPunctuation("https://en.wikipedia.org/wiki/Rust_(programming_language)).")).toBe(
      "https://en.wikipedia.org/wiki/Rust_(programming_language)",
    )
    expect(trimTrailingUrlPunctuation("https://example.com/items[0]]")).toBe("https://example.com/items[0]")
    expect(trimTrailingUrlPunctuation("https://example.com/a{b}}!")).toBe("https://example.com/a{b}")
  })
})

describe("findWebLinksOnLine", () => {
  it("detects multiple URLs on a single line with exact 1-based ranges", () => {
    const line = "See https://example.com/one, and (http://localhost:3000/two)."
    const buffer = makeBuffer([makeTextLine(line)])
    const links = findWebLinksOnLine(buffer, 1, 100)
    expect(links).toEqual([
      {
        text: "https://example.com/one",
        range: { start: { x: 5, y: 1 }, end: { x: 27, y: 1 } },
      },
      {
        text: "http://localhost:3000/two",
        range: { start: { x: 35, y: 1 }, end: { x: 59, y: 1 } },
      },
    ])
  })

  it("joins soft-wrapped URLs across 2 and 3 lines when queried from any wrapped row", () => {
    const row1 = "Open https://exam"
    const row2 = "ple.com/very/long"
    const row3 = "/path?ok=1. Done"
    const buffer = makeBuffer([makeTextLine(row1, false), makeTextLine(row2, true), makeTextLine(row3, true)])
    const expected = [
      {
        text: "https://example.com/very/long/path?ok=1",
        range: { start: { x: 6, y: 1 }, end: { x: 10, y: 3 } },
      },
    ]
    expect(findWebLinksOnLine(buffer, 1, 17)).toEqual(expected)
    expect(findWebLinksOnLine(buffer, 2, 17)).toEqual(expected)
    expect(findWebLinksOnLine(buffer, 3, 17)).toEqual(expected)
  })

  it("does not join adjacent lines that are not wrapped", () => {
    const buffer = makeBuffer([makeTextLine("https://example.com/", false), makeTextLine("next-line", false)])
    expect(findWebLinksOnLine(buffer, 1, 80)).toEqual([
      {
        text: "https://example.com/",
        range: { start: { x: 1, y: 1 }, end: { x: 20, y: 1 } },
      },
    ])
    expect(findWebLinksOnLine(buffer, 2, 80)).toEqual([])
  })

  it("maps columns accurately after wide characters and surrogate-pair emoji with spacer cells", () => {
    const specs: MockCellSpec[] = [
      { chars: "好", width: 2 },
      { chars: "", width: 0 },
      { chars: "😀", width: 2 },
      { chars: "", width: 0 },
      { chars: " ", width: 1 },
      ...Array.from("https://example.com", (char) => ({ chars: char, width: 1 })),
    ]
    const buffer = makeBuffer([makeCellLine(specs)])
    expect(findWebLinksOnLine(buffer, 1, 80)).toEqual([
      {
        text: "https://example.com",
        range: { start: { x: 6, y: 1 }, end: { x: 24, y: 1 } },
      },
    ])
  })

  it("ignores malformed URLs and unsafe protocols", () => {
    const buffer = makeBuffer([makeTextLine("bad https://. javascript:alert(1) file:///C:/a.txt")])
    expect(findWebLinksOnLine(buffer, 1, 80)).toEqual([])
  })
})
