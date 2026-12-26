import { useEffect, useState } from "react"

/** The right-side details inspector's width and collapsed state, kept across starts. */
export interface DetailsLayout {
  width: number
  collapsed: boolean
}

export type DetailsMode = "docked" | "overlay"

export interface DetailsGeometry {
  mode: DetailsMode
  shown: boolean
  width: number
  maxWidth: number
}

export const DETAILS_LAYOUT_KEY = "details-panel"
export const DEFAULT_DETAILS_WIDTH = 380
export const MINIMUM_DETAILS_WIDTH = 280
export const MAXIMUM_DETAILS_WIDTH = 640
/** Minimum room left for the entry list and terminal beside the docked inspector. */
export const MINIMUM_MAIN_WIDTH = 420
/** Below this content width, the inspector overlays the right edge instead of squeezing the list. */
export const DETAILS_OVERLAY_BREAKPOINT = MINIMUM_MAIN_WIDTH + MINIMUM_DETAILS_WIDTH
const OVERLAY_EDGE_MARGIN = 48

export const DEFAULT_DETAILS_LAYOUT: DetailsLayout = {
  width: DEFAULT_DETAILS_WIDTH,
  collapsed: false,
}

type StorageLike = Pick<Storage, "getItem" | "setItem">

function browserStorage(): StorageLike | undefined {
  return typeof localStorage === "undefined" ? undefined : localStorage
}

export function maxDetailsWidth(containerWidth: number, mode: DetailsMode): number {
  if (containerWidth <= 0) return MAXIMUM_DETAILS_WIDTH
  if (mode === "docked") {
    return Math.max(MINIMUM_DETAILS_WIDTH, Math.min(MAXIMUM_DETAILS_WIDTH, Math.floor(containerWidth - MINIMUM_MAIN_WIDTH)))
  }
  return Math.min(
    MAXIMUM_DETAILS_WIDTH,
    Math.max(Math.min(MINIMUM_DETAILS_WIDTH, Math.floor(containerWidth)), Math.floor(containerWidth - OVERLAY_EDGE_MARGIN)),
  )
}

export function clampDetailsWidth(wanted: number, containerWidth: number, mode: DetailsMode): number {
  const max = maxDetailsWidth(containerWidth, mode)
  const min = Math.min(MINIMUM_DETAILS_WIDTH, max)
  const value = Number.isFinite(wanted) ? wanted : DEFAULT_DETAILS_WIDTH
  return Math.min(max, Math.max(min, Math.round(value)))
}

export function resolveDetailsGeometry(
  containerWidth: number,
  layout: DetailsLayout,
  hasSelection: boolean,
): DetailsGeometry {
  const mode: DetailsMode = containerWidth > 0 && containerWidth < DETAILS_OVERLAY_BREAKPOINT ? "overlay" : "docked"
  const shown = mode === "docked" ? !layout.collapsed : !layout.collapsed && hasSelection
  const maxWidth = maxDetailsWidth(containerWidth, mode)
  const width = clampDetailsWidth(layout.width, containerWidth, mode)
  return { mode, shown, width, maxWidth }
}

export function readDetailsLayout(storage: StorageLike | undefined = browserStorage()): DetailsLayout {
  if (!storage) return DEFAULT_DETAILS_LAYOUT
  try {
    const raw = storage.getItem(DETAILS_LAYOUT_KEY)
    if (!raw) return DEFAULT_DETAILS_LAYOUT
    const parsed: unknown = JSON.parse(raw)
    if (typeof parsed !== "object" || parsed === null) return DEFAULT_DETAILS_LAYOUT
    const record = parsed as Partial<Record<keyof DetailsLayout, unknown>>
    const width =
      typeof record.width === "number" && Number.isFinite(record.width)
        ? Math.min(MAXIMUM_DETAILS_WIDTH, Math.max(MINIMUM_DETAILS_WIDTH, Math.round(record.width)))
        : DEFAULT_DETAILS_WIDTH
    const collapsed = typeof record.collapsed === "boolean" ? record.collapsed : false
    return { width, collapsed }
  } catch {
    return DEFAULT_DETAILS_LAYOUT
  }
}

export function saveDetailsLayout(layout: DetailsLayout, storage: StorageLike | undefined = browserStorage()): void {
  if (!storage) return
  try {
    storage.setItem(DETAILS_LAYOUT_KEY, JSON.stringify(layout))
  } catch {
    // Not remembered: the inspector starts at its default next time.
  }
}

/** The details inspector's width and collapsed state, saved as they change. */
export function useDetailsLayout() {
  const [layout, setLayout] = useState<DetailsLayout>(() => readDetailsLayout())
  useEffect(() => {
    saveDetailsLayout(layout)
  }, [layout])
  return [layout, setLayout] as const
}
