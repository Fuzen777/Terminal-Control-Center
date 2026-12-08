/**
 * The window's keyboard handling. Ctrl shortcuts are matched by `event.keyCode` (the Windows virtual key: A is 65, Z is
 * 90), never by `event.key`, so they work on layouts that type other characters on those keys (AGENTS.md → Rules).
 */

import type { Shortcut } from "./bindings/Shortcut"
import { strings } from "./strings"

/** Inputs that take no typing. */
const NON_TEXT_INPUTS = new Set(["checkbox", "radio", "button", "submit", "reset", "range", "color", "file", "image"])

/**
 * Whether the focused element takes typing (a text field, a select, anything editable). Looks only at the fields it
 * needs, so tests can pass a stand-in.
 */
export function isTextEntry(focused: unknown): boolean {
  if (typeof focused !== "object" || focused === null) return false
  const { tagName, type, isContentEditable } = focused as { tagName?: string; type?: string; isContentEditable?: boolean }
  if (isContentEditable) return true
  switch (tagName) {
    case "TEXTAREA":
    case "SELECT":
      return true
    case "INPUT":
      return !NON_TEXT_INPUTS.has((type ?? "text").toLowerCase())
    default:
      return false
  }
}

/**
 * Whether a right-click keeps the WebView's own menu: in a text field, where it offers Cut, Copy and Paste, or over
 * selected text, where it offers Copy. Anywhere else its Back, Reload, Save As and Print would act on the app's page
 * as if it were a website, so the click opens nothing.
 */
export function keepsPageMenu(clicked: unknown, selectedText: string): boolean {
  if (selectedText.trim() !== "") return true
  return isTextEntry(clicked) && (clicked as { tagName?: string }).tagName !== "SELECT"
}

/** Turns off the WebView's right-click menu outside text fields and selected text, for the whole window. */
export function limitPageMenu() {
  document.addEventListener("contextmenu", (event) => {
    if (!keepsPageMenu(event.target, window.getSelection()?.toString() ?? "")) event.preventDefault()
  })
}

/** The virtual keys of Shift, Ctrl, Alt and the two Windows keys: pressed alone, they don't end a shortcut. */
const MODIFIER_KEY_CODES = new Set([16, 17, 18, 91, 92])

const VK_SPACE = 32
const VK_F1 = 112
const VK_F12 = 123

/** The keys a key press makes, read by virtual key; null while only modifiers are down. Whether they can be a
 * shortcut is the app's to say (`Shortcut::check`). */
export function pressedShortcut(event: {
  keyCode: number
  ctrlKey: boolean
  altKey: boolean
  shiftKey: boolean
  metaKey: boolean
}): Shortcut | null {
  if (MODIFIER_KEY_CODES.has(event.keyCode)) return null
  return { ctrl: event.ctrlKey, alt: event.altKey, shift: event.shiftKey, win: event.metaKey, keyCode: event.keyCode }
}

/** A shortcut's keys as the UI writes them: "Ctrl+Shift+T", "Win+Space", "F9". */
export function shortcutKeys(shortcut: Shortcut): string[] {
  const names = strings.background.keys
  const keys: string[] = []
  if (shortcut.ctrl) keys.push(names.ctrl)
  if (shortcut.alt) keys.push(names.alt)
  if (shortcut.shift) keys.push(names.shift)
  if (shortcut.win) keys.push(names.win)
  const code = shortcut.keyCode
  if (code === VK_SPACE) keys.push(names.space)
  else if (code >= VK_F1 && code <= VK_F12) keys.push(`F${code - VK_F1 + 1}`)
  else keys.push(String.fromCharCode(code))
  return keys
}

/** Whether a key press happened in a run's terminal, whose keys belong to its script. */
export function inTerminal(target: unknown): boolean {
  return target instanceof Element && target.closest(".xterm") !== null
}

/** A key press, as the window's shortcuts read it. */
export interface KeyPress {
  keyCode: number
  key: string
  ctrlKey: boolean
  altKey: boolean
  shiftKey: boolean
  metaKey: boolean
}

/** What the window's own shortcuts do (DESIGN.md → Keyboard). */
export type WindowShortcut =
  | "focusSearch"
  | "nextRun"
  | "previousRun"
  | "togglePanel"
  | "findInTerminal"
  | "closeRun"

const VK_TAB = 9
const VK_F = 70
const VK_J = 74
const VK_W = 87

/**
 * Whether a key press in a terminal belongs to the app rather than to the script: Ctrl+Tab and any chord of Ctrl and
 * Shift. Everything else (Ctrl+C, Ctrl+R, Ctrl+L, Ctrl+D…) reaches the script.
 */
export function belongsToApp(press: KeyPress): boolean {
  if (!press.ctrlKey || press.altKey || press.metaKey) return false
  return press.shiftKey || press.keyCode === VK_TAB
}

/** The window's shortcut a key press makes, read by virtual key; null for any other key. */
export function windowShortcut(press: KeyPress, inATerminal: boolean): WindowShortcut | null {
  if (!press.ctrlKey || press.altKey || press.metaKey) return null
  if (press.keyCode === VK_TAB) return press.shiftKey ? "previousRun" : "nextRun"
  if (!press.shiftKey) return press.keyCode === VK_F && !inATerminal ? "focusSearch" : null
  switch (press.keyCode) {
    case VK_J:
      return "togglePanel"
    case VK_F:
      return inATerminal ? "findInTerminal" : null
    case VK_W:
      return inATerminal ? "closeRun" : null
    default:
      return null
  }
}

/**
 * Whether a key press types a character that should go to the search instead: one character, without Ctrl, Alt or
 * Win (AltGr, which is Ctrl and Alt together, types too), and not Space, which a list leaves alone.
 */
export function typesIntoSearch(press: KeyPress): boolean {
  if (press.metaKey || press.ctrlKey !== press.altKey) return false
  return [...press.key].length === 1 && press.key !== " "
}

/** The run after (`step` 1) or before (`step` -1) the shown one, going round; null without runs. */
export function neighborRun<Run>(runs: readonly Run[], shown: Run | null, step: 1 | -1): Run | null {
  if (runs.length === 0) return null
  const position = shown === null ? -1 : runs.indexOf(shown)
  if (position === -1) return step === 1 ? runs[0] : runs[runs.length - 1]
  return runs[(position + step + runs.length) % runs.length]
}

/** The window's shortcuts as tooltips show them. */
export const SHORTCUT_KEYS = {
  focusSearch: "Ctrl+F",
  togglePanel: "Ctrl+Shift+J",
  findInTerminal: "Ctrl+Shift+F",
  closeRun: "Ctrl+Shift+W",
} as const
