import { useContext, useRef, useState, type ReactNode } from "react"
import { createPortal } from "react-dom"
import { useEasedHeight } from "../motion"
import { strings } from "../strings"
import { DetailsDockContext, FlatCardContext } from "../detailsDock"
import { Collapsible } from "./Collapsible"

/**
 * The selected item's details, in a panel along the bottom of the content layer, across its whole width and flush with
 * its edges, so the list above doesn't move. It rises from the bottom as it opens, the list ending above it as it goes,
 * and sinks back as it closes, still showing what it held; showing a taller or a shorter item, its height eases to it.
 * When the details are taller than half the window, the panel scrolls. Without children (nothing selected), it's
 * closed.
 */
export function DetailsDock({ children }: { children: ReactNode }) {
  const slot = useContext(DetailsDockContext)
  const open = children !== null && children !== undefined && children !== false
  const [kept, setKept] = useState<ReactNode>(children)
  if (open && children !== kept) setKept(children)
  if (!slot) return null
  return createPortal(
    <Collapsible open={open}>
      <DetailsPanel>{open ? children : kept}</DetailsPanel>
    </Collapsible>,
    slot,
  )
}

/** The panel itself, drawn while it's open or closing: the item's card, its height easing from one item to the next. */
function DetailsPanel({ children }: { children: ReactNode }) {
  const panel = useRef<HTMLElement>(null)
  const row = useRef<HTMLDivElement>(null)
  useEasedHeight(panel, row)
  return (
    <section
      ref={panel}
      aria-label={strings.details.label}
      className="max-h-[50vh] overflow-y-auto border-t border-line bg-card px-6 py-1"
    >
      <div ref={row}>
        <FlatCardContext value>{children}</FlatCardContext>
      </div>
    </section>
  )
}
