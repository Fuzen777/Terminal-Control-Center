import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react"
import { createPortal } from "react-dom"

/** How long the pointer rests on a control, or the keyboard's focus stays on it, before its tooltip shows. */
const SHOW_AFTER_MS = 500
/** Moving to another control this soon after a tooltip closed shows the next one at once. */
const STAYS_WARM_FOR_MS = 300
/** Space between the element and its tooltip (room for the arrow), and between a tooltip and the window's edges. */
const GAP_PX = 8
const EDGE_PX = 8
/** Half the arrow's width, and the room it keeps from the tooltip's rounded corners. */
const ARROW_HALF_PX = 5
const ARROW_INSET_PX = 12

/** When the last tooltip closed, so a pointer moving along a row of buttons doesn't wait at each one. */
let lastHiddenAt = 0

interface TooltipProps {
  /**
   * What the tooltip says. An icon-only control carries it as its accessible name too (an `aria-label`). Each line
   * after the first is drawn in a softer shade.
   */
  label: string
  /** The control's keyboard shortcut, written `Ctrl+Shift+J`: shown after the label as one key cap per key. */
  keys?: string
  /**
   * Shows the tooltip only while the element in it is cut short (its text truncated), since otherwise it repeats what
   * the element already shows in full.
   */
  onlyWhenTruncated?: boolean
  /** Classes for the wrapper in place of `inline-flex shrink-0`, such as `flex min-w-0 flex-1`, so a truncating element
   * inside can shrink. */
  className?: string
  children: ReactNode
}

/** Whether the wrapper's element is cut short: its text overflows its box. */
function truncated(anchor: HTMLElement): boolean {
  const element = (anchor.firstElementChild as HTMLElement | null) ?? anchor
  return element.scrollWidth > element.clientWidth || element.scrollHeight > element.clientHeight + 1
}

/**
 * Shows `label` in a chip under its children (over them when there's no room below), with an arrow pointing at them,
 * once the pointer rests on them for half a second, or at once when the keyboard's focus reaches them. A press, Escape,
 * scrolling or leaving closes it. It listens on a wrapper, so a disabled button inside still shows it, and it's drawn
 * over everything in a portal, so a card's clipping never cuts it. Every hover text in the app is one of these, never
 * a native `title` (the workspace DESIGN.md → Tooltips).
 */
export function Tooltip({ label, keys, onlyWhenTruncated = false, className, children }: TooltipProps) {
  const anchor = useRef<HTMLSpanElement>(null)
  const box = useRef<HTMLDivElement>(null)
  const arrow = useRef<HTMLDivElement>(null)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const [shown, setShown] = useState(false)
  // After a press, the tooltip stays away until the pointer leaves, so it doesn't cover what the press opened.
  const pressed = useRef(false)

  const showAfter = (delay: number) => {
    if (pressed.current || label === "") return
    if (onlyWhenTruncated && anchor.current && !truncated(anchor.current)) return
    clearTimeout(timer.current)
    timer.current = setTimeout(() => setShown(true), Date.now() - lastHiddenAt < STAYS_WARM_FOR_MS ? 0 : delay)
  }

  const hide = useCallback(() => {
    clearTimeout(timer.current)
    setShown((wasShown) => {
      if (wasShown) lastHiddenAt = Date.now()
      return false
    })
  }, [])

  useEffect(() => () => clearTimeout(timer.current), [])

  useEffect(() => {
    if (!shown) return
    const hideOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") hide()
    }
    document.addEventListener("keydown", hideOnEscape)
    window.addEventListener("scroll", hide, true)
    window.addEventListener("resize", hide)
    return () => {
      document.removeEventListener("keydown", hideOnEscape)
      window.removeEventListener("scroll", hide, true)
      window.removeEventListener("resize", hide)
    }
  }, [shown, hide])

  // Placed before the browser paints, so the box never shows in the wrong place. It's drawn hidden at the top left,
  // measured, then moved: centered on an element narrower than it, starting at the left edge of a wider one (so a
  // truncated text's full version starts where it does), and kept inside the window.
  useLayoutEffect(() => {
    const shownBox = box.current
    const shownArrow = arrow.current
    if (!shown || !anchor.current || !shownBox || !shownArrow) return
    const around = anchor.current.getBoundingClientRect()
    const { width, height } = shownBox.getBoundingClientRect()
    const below = around.bottom + GAP_PX
    const fitsBelow = below + height + EDGE_PX <= window.innerHeight
    const top = Math.max(fitsBelow ? below : around.top - GAP_PX - height, EDGE_PX)
    const wanted = around.width > width ? around.left : around.left + around.width / 2 - width / 2
    const left = Math.min(Math.max(wanted, EDGE_PX), window.innerWidth - width - EDGE_PX)
    shownBox.style.left = `${left}px`
    shownBox.style.top = `${top}px`
    const pointedAt = Math.min(around.left + around.width / 2, left + width - ARROW_INSET_PX)
    shownArrow.style.left = `${Math.max(pointedAt, left + ARROW_INSET_PX) - left - ARROW_HALF_PX}px`
    shownArrow.style.top = fitsBelow ? `${-ARROW_HALF_PX}px` : `${height - ARROW_HALF_PX}px`
    shownBox.style.visibility = "visible"
  }, [shown, label])

  const [firstLine, ...otherLines] = label.split("\n")
  return (
    <span
      ref={anchor}
      className={className ?? "inline-flex shrink-0"}
      onPointerEnter={() => showAfter(SHOW_AFTER_MS)}
      onPointerLeave={() => {
        pressed.current = false
        hide()
      }}
      onPointerDown={() => {
        pressed.current = true
        hide()
      }}
      onFocus={(event) => {
        if (event.target.matches(":focus-visible")) showAfter(0)
      }}
      onBlur={hide}
    >
      {children}
      {shown &&
        createPortal(
          <div
            ref={box}
            aria-hidden
            style={{ left: 0, top: 0, visibility: "hidden" }}
            className="pointer-events-none fixed z-50 max-w-md animate-tooltip-in rounded-lg bg-tooltip px-2 py-1 text-xs break-words whitespace-pre-line text-on-tooltip shadow-md [overflow-wrap:anywhere]"
          >
            <div ref={arrow} className="absolute size-2.5 rotate-45 bg-tooltip" />
            <div className="relative flex items-center gap-2">
              <span className={otherLines.length > 0 ? "font-medium" : undefined}>{firstLine}</span>
              {keys && (
                <span className="flex gap-0.5">
                  {keys.split("+").map((key) => (
                    <kbd key={key} className="rounded bg-tooltip-key px-1 font-sans text-[11px]">
                      {key}
                    </kbd>
                  ))}
                </span>
              )}
            </div>
            {otherLines.length > 0 && <div className="relative text-on-tooltip-soft">{otherLines.join("\n")}</div>}
          </div>,
          document.body,
        )}
    </span>
  )
}
