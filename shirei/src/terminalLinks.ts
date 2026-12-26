import type { IBufferRange } from "@xterm/xterm"

/*
  Pure, DOM-free helpers for detecting plain web URLs across wrapped terminal lines and validating external link
  schemes for both plain-text links and OSC 8 hyperlinks.
*/

const SAFE_LINK_PROTOCOLS = new Set(["http:", "https:", "mailto:"])
const MAX_WRAP_LINES = 20
const WEB_URL_REGEX = /\bhttps?:\/\/[^\s<>'"`]+/gi
const ALWAYS_TRIM_TRAILING = new Set([".", ",", ";", ":", "!", "?", "'", '"', "`", "<", ">", "\u2019", "\u201d"])
const BALANCED_CLOSERS: Record<string, string> = {
  ")": "(",
  "]": "[",
  "}": "{",
}

export interface TerminalCellView {
  getChars(): string
  getWidth(): number
}

export interface TerminalLineView {
  readonly isWrapped: boolean
  readonly length: number
  getCell(column: number, cell?: TerminalCellView): TerminalCellView | undefined
}

export interface TerminalBufferView {
  readonly length: number
  getLine(lineIndex: number): TerminalLineView | undefined
}

export interface DetectedTerminalLink {
  text: string
  range: IBufferRange
}

interface CellPosition {
  startX: number
  endX: number
  y: number
}

function findFirstControlCharIndex(text: string): number {
  for (let index = 0; index < text.length; index++) {
    const code = text.charCodeAt(index)
    if (code <= 0x1f || code === 0x7f) return index
  }
  return -1
}

function countOccurrences(text: string, character: string): number {
  let count = 0
  for (let index = 0; index < text.length; index++) {
    if (text[index] === character) count++
  }
  return count
}

/**
 * Validates that `raw` is a syntactically valid external link using an allowed scheme (`http:`, `https:`, `mailto:`)
 * with no ASCII control characters. Returns the trimmed URL or `null`.
 */
export function parseSafeExternalUrl(raw: string): string | null {
  const trimmed = raw.trim()
  if (trimmed === "" || findFirstControlCharIndex(trimmed) !== -1) return null
  let parsed: URL
  try {
    parsed = new URL(trimmed)
  } catch {
    return null
  }
  if (!SAFE_LINK_PROTOCOLS.has(parsed.protocol)) return null
  if (parsed.protocol === "http:" || parsed.protocol === "https:") {
    return parsed.hostname.length > 0 && parsed.hostname.replaceAll(".", "") !== "" ? trimmed : null
  }
  // mailto:
  return parsed.pathname.length > 0 || parsed.search.length > 0 ? trimmed : null
}

/** Whether `raw` is allowed to be hovered and opened externally. */
export function isSafeExternalUrl(raw: string): boolean {
  return parseSafeExternalUrl(raw) !== null
}

/**
 * Removes trailing prose punctuation from a detected URL while preserving balanced closing parentheses, brackets, and
 * braces (for example Wikipedia URLs ending in `)`).
 */
export function trimTrailingUrlPunctuation(raw: string): string {
  let end = raw.length
  while (end > 0) {
    const lastChar = raw[end - 1]
    if (ALWAYS_TRIM_TRAILING.has(lastChar)) {
      end--
      continue
    }
    const opener = BALANCED_CLOSERS[lastChar]
    if (opener !== undefined) {
      const candidate = raw.slice(0, end)
      if (countOccurrences(candidate, lastChar) > countOccurrences(candidate, opener)) {
        end--
        continue
      }
    }
    break
  }
  return raw.slice(0, end)
}

/**
 * Finds plain `http://` and `https://` links overlapping the 1-based `bufferLineNumber`, joining soft-wrapped rows
 * around it and returning 1-based inclusive xterm.js buffer ranges.
 */
export function findWebLinksOnLine(
  buffer: TerminalBufferView,
  bufferLineNumber: number,
  cols: number,
): DetectedTerminalLink[] {
  const targetIndex = bufferLineNumber - 1
  if (targetIndex < 0 || targetIndex >= buffer.length || cols <= 0) return []
  if (!buffer.getLine(targetIndex)) return []

  let startIndex = targetIndex
  let walkedBack = 0
  while (walkedBack < MAX_WRAP_LINES && startIndex > 0) {
    const currentLine = buffer.getLine(startIndex)
    const previousLine = buffer.getLine(startIndex - 1)
    if (!currentLine?.isWrapped || !previousLine) break
    startIndex--
    walkedBack++
  }

  let endIndex = targetIndex
  let walkedForward = 0
  while (walkedForward < MAX_WRAP_LINES && endIndex + 1 < buffer.length) {
    const nextLine = buffer.getLine(endIndex + 1)
    if (!nextLine?.isWrapped) break
    endIndex++
    walkedForward++
  }

  const textParts: string[] = []
  const cellPositions: CellPosition[] = []
  for (let rowIndex = startIndex; rowIndex <= endIndex; rowIndex++) {
    const line = buffer.getLine(rowIndex)
    if (!line) continue
    const maxCol = Math.min(line.length, cols)
    const y = rowIndex + 1
    for (let col = 0; col < maxCol; col++) {
      const cell = line.getCell(col)
      const width = cell?.getWidth() ?? 1
      // Width 0 cells are spacers immediately following a wide character.
      if (width === 0) continue
      const chars = cell?.getChars() ?? ""
      const position: CellPosition = {
        startX: col + 1,
        endX: col + Math.max(width, 1),
        y,
      }
      const text = chars === "" ? " " : chars
      textParts.push(text)
      for (let unitIndex = 0; unitIndex < text.length; unitIndex++) {
        cellPositions.push(position)
      }
    }
  }

  const joined = textParts.join("")
  if (joined === "") return []

  const links: DetectedTerminalLink[] = []
  WEB_URL_REGEX.lastIndex = 0
  let match: RegExpExecArray | null
  while ((match = WEB_URL_REGEX.exec(joined)) !== null) {
    const controlIndex = findFirstControlCharIndex(match[0])
    const rawCandidate = controlIndex === -1 ? match[0] : match[0].slice(0, controlIndex)
    const cleaned = trimTrailingUrlPunctuation(rawCandidate)
    if (cleaned === "") continue
    const safeUrl = parseSafeExternalUrl(cleaned)
    if (safeUrl === null) continue
    const startPosition = cellPositions[match.index]
    const endPosition = cellPositions[match.index + cleaned.length - 1]
    if (!startPosition || !endPosition) continue
    if (startPosition.y <= bufferLineNumber && endPosition.y >= bufferLineNumber) {
      links.push({
        text: safeUrl,
        range: {
          start: { x: startPosition.startX, y: startPosition.y },
          end: { x: endPosition.endX, y: endPosition.y },
        },
      })
    }
  }

  return links
}
