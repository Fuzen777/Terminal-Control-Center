import type { ReactNode, Ref, UIEventHandler } from "react"
import { classes } from "./styles"

interface PageProps {
  title: string
  /** Buttons for the whole view, on the title's right. */
  actions?: ReactNode
  /** How the view shows its list (`PickerViewControls`), at the header's right end, after the actions, so it stays
   * where it is whatever the actions are, and in sight however far the list is scrolled. */
  viewControls?: ReactNode
  /** The element that scrolls, for a view that draws only the rows on screen. */
  scrollRef?: Ref<HTMLDivElement>
  /** Called as the content scrolls, such as for Settings to tell the sidebar which section shows. */
  onScroll?: UIEventHandler<HTMLDivElement>
  /** Title and content at most 768 px wide, centered in the content layer, for a view of settings rather than a list. */
  narrow?: boolean
  children?: ReactNode
}

/** A view's frame: its title, then content that scrolls on its own. */
export function Page({ title, actions, viewControls, scrollRef, onScroll, narrow = false, children }: PageProps) {
  const column = narrow ? "mx-auto w-full max-w-3xl" : undefined
  const heading = (
    <>
      <h1 className="text-xl font-semibold">{title}</h1>
      {(actions || viewControls) && (
        <div className="flex flex-wrap items-center justify-end gap-2">
          {actions}
          {/* Set apart from the actions, and wrapping under them as one when the window is narrow. */}
          {viewControls && <div className={actions ? "ml-2" : undefined}>{viewControls}</div>}
        </div>
      )}
    </>
  )
  const headingRow = "flex flex-wrap items-center justify-between gap-x-4 gap-y-2"
  return (
    <section className="flex h-full flex-col">
      {narrow ? (
        // Keeps the scrollbar's room, as the content under it does, so its column lines up with the content's.
        <header className="overflow-hidden px-6 pt-5 pb-3 [scrollbar-gutter:stable]">
          <div className={classes(headingRow, column)}>{heading}</div>
        </header>
      ) : (
        <header className={classes(headingRow, "px-6 pt-5 pb-3")}>{heading}</header>
      )}
      {/* The scrollbar's room is kept while there's nothing to scroll, so nothing moves sideways when it comes: a list
          growing longer, or the details panel taking room from it. */}
      <div ref={scrollRef} onScroll={onScroll} className="min-h-0 flex-1 overflow-auto px-6 pb-6 [scrollbar-gutter:stable]">
        {narrow ? <div className={column}>{children}</div> : children}
      </div>
    </section>
  )
}
