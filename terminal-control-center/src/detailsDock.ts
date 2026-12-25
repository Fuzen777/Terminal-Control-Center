import { createContext } from "react"
import type { DetailsLayout } from "./detailsLayout"

export interface DetailsDockSlot {
  element: HTMLElement
  layout: DetailsLayout
  onLayoutChange: (layout: DetailsLayout) => void
  containerWidth: number
}

/** Where the right-side details inspector mounts (`components/DetailsDock.tsx`), beside both the entry list and the
 * terminal panel (App.tsx). */
export const DetailsDockContext = createContext<DetailsDockSlot | null>(null)

/** Inside the details panel, the item's card is the panel itself: the outermost `Card` there draws no frame of its own,
 * and the cards inside it draw theirs again. */
export const FlatCardContext = createContext(false)
