import type { Entry } from "./bindings/Entry"
import type { PowerShellParameter } from "./bindings/PowerShellParameter"

export interface DetailsSections {
  settings: boolean
  source: boolean
}

export const DETAILS_SECTIONS_KEY = "details-sections"

export const DEFAULT_DETAILS_SECTIONS: DetailsSections = {
  settings: false,
  source: false,
}

/** Reads persisted open/closed state for collapsible Details sections, defaulting collapsed. */
export function readDetailsSections(storage: Pick<Storage, "getItem"> | undefined = safeLocalStorage()): DetailsSections {
  if (!storage) return { ...DEFAULT_DETAILS_SECTIONS }
  try {
    const raw = storage.getItem(DETAILS_SECTIONS_KEY)
    if (!raw) return { ...DEFAULT_DETAILS_SECTIONS }
    const parsed: unknown = JSON.parse(raw)
    if (typeof parsed !== "object" || parsed === null) return { ...DEFAULT_DETAILS_SECTIONS }
    const record = parsed as Record<string, unknown>
    return {
      settings: record.settings === true,
      source: record.source === true,
    }
  } catch {
    return { ...DEFAULT_DETAILS_SECTIONS }
  }
}

export function saveDetailsSections(
  sections: DetailsSections,
  storage: Pick<Storage, "setItem"> | undefined = safeLocalStorage(),
): void {
  if (!storage) return
  try {
    storage.setItem(DETAILS_SECTIONS_KEY, JSON.stringify(sections))
  } catch {
    // Ignore storage quota / privacy errors.
  }
}

function safeLocalStorage(): Storage | undefined {
  try {
    return typeof window === "undefined" ? undefined : window.localStorage
  } catch {
    return undefined
  }
}

/** Whether an entry carries any explicit override in its root config (`.shirei.toml`). */
export function hasCustomSettings(entry: Entry): boolean {
  const { settings } = entry
  return (
    settings.name !== null ||
    settings.description !== null ||
    settings.folder !== null ||
    settings.interpreter !== null ||
    settings.mode !== null ||
    settings.confirm !== null ||
    settings.ongoing !== null ||
    settings.icon !== null ||
    settings.iconColor !== null ||
    settings.hidden
  )
}

/** Concise working-folder label plus full path for tooltips. */
export function workingFolderLabel(
  entry: Entry,
  fullPath: string | undefined,
): { display: string; full: string } {
  if (entry.command !== null) {
    const configured = entry.command.folder.trim()
    const display = configured === "" || configured === "." ? "." : lastPathSegment(configured)
    return { display, full: fullPath ?? (configured || ".") }
  }
  if (entry.settings.folder !== null && entry.settings.folder.trim() !== "") {
    const configured = entry.settings.folder.trim()
    return { display: lastPathSegment(configured), full: configured }
  }
  const source = fullPath ?? entry.key.path
  const parent = parentDirectory(source)
  return { display: lastPathSegment(parent) || ".", full: parent || source }
}

function parentDirectory(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "")
  const slash = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"))
  return slash >= 0 ? trimmed.slice(0, slash) : ""
}

function lastPathSegment(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "")
  const slash = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"))
  return slash >= 0 ? trimmed.slice(slash + 1) : trimmed
}

// --- PowerShell argument parsing & bidirectional updates ---

interface ArgToken {
  raw: string
  value: string
}

/** Quotes an argument value when empty or containing whitespace or double quotes. */
export function formatWindowsArg(value: string): string {
  if (value !== "" && !/[\s"]/.test(value)) return value
  return `"${value.replace(/"/g, '\\"')}"`
}

/** Tokenizes a command-line argument string while preserving raw token slices. */
function tokenizeArgs(input: string): ArgToken[] {
  const tokens: ArgToken[] = []
  let index = 0
  while (index < input.length) {
    while (index < input.length && /\s/.test(input[index])) index += 1
    if (index >= input.length) break
    const start = index
    let value = ""
    while (index < input.length && !/\s/.test(input[index])) {
      const ch = input[index]
      if (ch === '"') {
        index += 1
        while (index < input.length && input[index] !== '"') {
          if (input[index] === "\\" && index + 1 < input.length && input[index + 1] === '"') {
            value += '"'
            index += 2
          } else {
            value += input[index]
            index += 1
          }
        }
        if (index < input.length && input[index] === '"') index += 1
        continue
      }
      if (ch === "'") {
        index += 1
        while (index < input.length && input[index] !== "'") {
          value += input[index]
          index += 1
        }
        if (index < input.length && input[index] === "'") index += 1
        continue
      }
      value += ch
      index += 1
    }
    tokens.push({ raw: input.slice(start, index), value })
  }
  return tokens
}

function matchParamToken(
  token: ArgToken,
): { nameLower: string; inlineValue: string | null } | null {
  const text = token.value
  if (!text.startsWith("-") || text.length < 2) return null
  const body = text.slice(1)
  const colon = body.indexOf(":")
  const name = colon >= 0 ? body.slice(0, colon) : body
  if (!/^[A-Za-z][A-Za-z0-9_-]*$/.test(name)) return null
  const inlineValue = colon >= 0 ? body.slice(colon + 1) : null
  return { nameLower: name.toLowerCase(), inlineValue }
}

export interface ParsedPowerShellArgs {
  switches: Record<string, boolean>
  values: Record<string, string>
}

/** Extracts active switch and value parameters from `argsText` matching `parameters` case-insensitively. */
export function parsePowerShellArgs(
  argsText: string,
  parameters: readonly PowerShellParameter[],
): ParsedPowerShellArgs {
  const lookup = new Map<string, PowerShellParameter>()
  for (const parameter of parameters) {
    lookup.set(parameter.name.toLowerCase(), parameter)
  }
  const switches: Record<string, boolean> = {}
  const values: Record<string, string> = {}
  const tokens = tokenizeArgs(argsText)
  for (let index = 0; index < tokens.length; index += 1) {
    const matched = matchParamToken(tokens[index])
    if (!matched) continue
    const parameter = lookup.get(matched.nameLower)
    if (!parameter) continue
    if (parameter.kind === "switch") {
      const normalized = matched.inlineValue?.toLowerCase()
      switches[parameter.name] = normalized !== "$false" && normalized !== "false" && normalized !== "0"
      continue
    }
    if (matched.inlineValue !== null) {
      values[parameter.name] = matched.inlineValue
      continue
    }
    const next = tokens[index + 1]
    if (!next) {
      values[parameter.name] = ""
      continue
    }
    const nextMatch = matchParamToken(next)
    if (nextMatch && lookup.has(nextMatch.nameLower)) {
      values[parameter.name] = ""
      continue
    }
    values[parameter.name] = next.value
    index += 1
  }
  return { switches, values }
}

/** Toggles a PowerShell `[switch]` parameter while preserving unrelated arguments verbatim. */
export function updatePowerShellSwitch(argsText: string, name: string, enabled: boolean): string {
  const targetLower = name.toLowerCase()
  const tokens = tokenizeArgs(argsText)
  const kept: string[] = []
  for (const token of tokens) {
    const matched = matchParamToken(token)
    if (matched && matched.nameLower === targetLower) continue
    kept.push(token.raw)
  }
  if (enabled) kept.push(`-${name}`)
  return kept.join(" ")
}

/** Sets, updates in-place, or removes a PowerShell value parameter while preserving unrelated arguments verbatim. */
export function updatePowerShellValue(
  argsText: string,
  name: string,
  value: string,
  knownParams: readonly PowerShellParameter[],
): string {
  const targetLower = name.toLowerCase()
  const knownNames = new Set(knownParams.map((parameter) => parameter.name.toLowerCase()))
  const tokens = tokenizeArgs(argsText)
  const result: string[] = []
  let replaced = false
  const formatted = value === "" ? null : `-${name} ${formatWindowsArg(value)}`

  for (let index = 0; index < tokens.length; index += 1) {
    const token = tokens[index]
    const matched = matchParamToken(token)
    if (matched && matched.nameLower === targetLower) {
      // Skip following value token if there was no inline `:value` and the next token isn't another known flag.
      if (matched.inlineValue === null && index + 1 < tokens.length) {
        const nextMatch = matchParamToken(tokens[index + 1])
        if (!nextMatch || !knownNames.has(nextMatch.nameLower)) {
          index += 1
        }
      }
      if (formatted !== null && !replaced) {
        result.push(formatted)
        replaced = true
      }
      continue
    }
    result.push(token.raw)
  }

  if (formatted !== null && !replaced) {
    result.push(formatted)
  }
  return result.join(" ")
}
