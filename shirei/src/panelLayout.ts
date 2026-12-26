import { useEffect, useState } from "react"

/** The panel's height, and whether it's collapsed to its tabs or fills the content layer. Kept across starts. */
export interface PanelLayout {
  height: number
  collapsed: boolean
  maximized: boolean
}

const LAYOUT_KEY = "terminal-panel"
const DEFAULT_LAYOUT: PanelLayout = { height: 320, collapsed: false, maximized: false }
export const MINIMUM_HEIGHT = 120
/** What the panel leaves of the content layer above it, at its tallest. */
export const ROOM_KEPT_ABOVE = 120

function readLayout(): PanelLayout {
  try {
    const saved = localStorage.getItem(LAYOUT_KEY)
    return saved ? { ...DEFAULT_LAYOUT, ...(JSON.parse(saved) as Partial<PanelLayout>) } : DEFAULT_LAYOUT
  } catch {
    return DEFAULT_LAYOUT
  }
}

/** The panel's layout, saved as it changes. */
export function usePanelLayout() {
  const [layout, setLayout] = useState(readLayout)
  useEffect(() => {
    try {
      localStorage.setItem(LAYOUT_KEY, JSON.stringify(layout))
    } catch {
      // Not kept: the panel starts at its default next time.
    }
  }, [layout])
  return [layout, setLayout] as const
}
