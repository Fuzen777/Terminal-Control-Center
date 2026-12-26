import { useEffect, useId, useLayoutEffect, useRef, type ReactNode } from "react"
import { createPortal } from "react-dom"

interface ModalProps {
  title: string
  /** Escape, Cancel and a click on the backdrop close it without acting. */
  onClose: () => void
  children: ReactNode
  /** Its buttons, at the bottom right: Cancel (`ghost`), then the confirming action. */
  actions: ReactNode
}

/**
 * A dialog over the whole window (DESIGN.md → Modals): the backdrop, then a card at most 85% of the window's height,
 * scrolling inside, with its title, its contents and its actions. Its first field, or else its first button, has the
 * focus, which goes back to what had it when it closes.
 */
export function Modal({ title, onClose, children, actions }: ModalProps) {
  const card = useRef<HTMLDivElement>(null)
  const titleId = useId()
  const close = useRef(onClose)
  useLayoutEffect(() => {
    close.current = onClose
  })

  useEffect(() => {
    const before = document.activeElement as HTMLElement | null
    const first =
      card.current?.querySelector<HTMLElement>("input, textarea, select") ??
      card.current?.querySelector<HTMLElement>("button")
    first?.focus()
    return () => before?.focus()
  }, [])

  return createPortal(
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-backdrop p-6"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) close.current()
      }}
    >
      <div
        ref={card}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation()
            close.current()
          }
        }}
        className="flex max-h-[85vh] w-full max-w-lg flex-col gap-4 overflow-y-auto rounded-xl border border-line-strong bg-bg p-5 shadow-lg"
      >
        <h2 id={titleId} className="text-base font-semibold">
          {title}
        </h2>
        {children}
        <div className="flex justify-end gap-2">{actions}</div>
      </div>
    </div>,
    document.body,
  )
}
