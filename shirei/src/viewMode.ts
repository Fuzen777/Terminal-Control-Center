/** How the entries area renders items: compact rows, detailed cards, or dense launcher tiles. */
export type EntryViewMode = "list" | "cards" | "tiles"

export const entryViewModes: readonly EntryViewMode[] = ["list", "cards", "tiles"]

const VIEW_MODE_KEY = "shirei.viewMode"

/** The global view mode chosen last; List until one is chosen. */
export function readViewMode(storage?: Pick<Storage, "getItem">): EntryViewMode {
  const target = storage ?? safeLocalStorage()
  if (!target) return "list"
  try {
    const stored = target.getItem(VIEW_MODE_KEY)
    return entryViewModes.find((mode) => mode === stored) ?? "list"
  } catch {
    return "list"
  }
}

export function saveViewMode(mode: EntryViewMode, storage?: Pick<Storage, "setItem">): void {
  const target = storage ?? safeLocalStorage()
  if (!target) return
  try {
    target.setItem(VIEW_MODE_KEY, mode)
  } catch {
    // Not remembered: the view mode still applies until the window reloads.
  }
}

function safeLocalStorage(): Storage | undefined {
  try {
    return typeof window === "undefined" ? undefined : window.localStorage
  } catch {
    return undefined
  }
}
