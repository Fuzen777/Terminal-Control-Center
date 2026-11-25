/**
 * The window's keyboard handling. Ctrl shortcuts are matched by `event.keyCode` (the Windows virtual key: A is 65, Z is
 * 90), never by `event.key`, so they work on layouts that type other characters on those keys (AGENTS.md → Rules).
 */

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
