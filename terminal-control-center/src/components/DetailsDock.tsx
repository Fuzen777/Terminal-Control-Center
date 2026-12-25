import { useContext, type KeyboardEvent, type PointerEvent, type ReactNode } from "react"
import { createPortal } from "react-dom"
import { PanelRight, PanelRightClose } from "lucide-react"
import { DetailsDockContext, FlatCardContext } from "../detailsDock"
import { clampDetailsWidth, resolveDetailsGeometry } from "../detailsLayout"
import { strings } from "../strings"
import { IconButton } from "./IconButton"
import { classes } from "./styles"

interface DetailsDockProps {
  children: ReactNode
  /** Clears the selected entry when Escape is pressed inside the inspector. */
  onClearSelection?: () => void
}

/**
 * The full-height, collapsible, resizable right-side details inspector. Always stays docked beside the entry list and
 * terminal panel on wide windows so selecting or switching entries never shifts either vertically; switches to an
 * overlay drawer below `DETAILS_OVERLAY_BREAKPOINT`.
 */
export function DetailsDock({ children, onClearSelection }: DetailsDockProps) {
  const slot = useContext(DetailsDockContext)
  if (!slot) return null
  const hasSelection = children !== null && children !== undefined && children !== false
  const geometry = resolveDetailsGeometry(slot.containerWidth, slot.layout, hasSelection)
  if (!geometry.shown) return null

  const startResizing = (event: PointerEvent<HTMLDivElement>) => {
    const handle = event.currentTarget
    handle.setPointerCapture(event.pointerId)
    const startX = event.clientX
    const startWidth = geometry.width
    const { containerWidth, layout, onLayoutChange } = slot
    const { mode } = geometry
    const move = (moved: globalThis.PointerEvent) => {
      const width = clampDetailsWidth(startWidth + (startX - moved.clientX), containerWidth, mode)
      onLayoutChange({ ...layout, width })
    }
    const end = () => {
      handle.removeEventListener("pointermove", move)
      handle.removeEventListener("pointerup", end)
      handle.removeEventListener("pointercancel", end)
    }
    handle.addEventListener("pointermove", move)
    handle.addEventListener("pointerup", end)
    handle.addEventListener("pointercancel", end)
  }

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key !== "Escape" || event.defaultPrevented || !hasSelection || !onClearSelection) return
    if (event.ctrlKey || event.altKey || event.shiftKey || event.metaKey) return
    event.preventDefault()
    event.stopPropagation()
    onClearSelection()
  }

  return createPortal(
    <aside
      aria-label={strings.details.label}
      style={{ width: geometry.width }}
      onKeyDown={onKeyDown}
      className={classes(
        "relative flex h-full min-h-0 flex-col border-l border-line bg-card",
        geometry.mode === "overlay" && "absolute inset-y-0 right-0 z-20 shadow-lg",
      )}
    >
      <div
        role="separator"
        aria-orientation="vertical"
        aria-label={strings.details.resize}
        onPointerDown={startResizing}
        className="absolute inset-y-0 -left-1 z-10 w-2 cursor-col-resize"
      />
      <div className="flex h-10 shrink-0 items-center justify-between gap-2 border-b border-line px-3">
        <span className="text-xs font-semibold text-fg-secondary">{strings.details.label}</span>
        <IconButton
          label={strings.details.collapse}
          icon={PanelRightClose}
          onClick={() => slot.onLayoutChange({ ...slot.layout, collapsed: true })}
        />
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-4 py-3 [scrollbar-gutter:stable]">
        {hasSelection ? (
          <FlatCardContext value>{children}</FlatCardContext>
        ) : (
          <div className="flex h-full flex-col items-center justify-center gap-2 text-center">
            <PanelRight size={24} className="text-fg-muted" />
            <p className="text-xs text-fg-muted">{strings.details.empty}</p>
          </div>
        )}
      </div>
    </aside>,
    slot.element,
  )
}
