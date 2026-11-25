import { createContext } from "react"

/** Where the details panel goes (`components/DetailsDock.tsx`): an element at the bottom of the content layer, under
 * the list (App.tsx). */
export const DetailsDockContext = createContext<HTMLElement | null>(null)

/** Inside the details panel, the item's card is the panel itself: the outermost `Card` there draws no frame of its own,
 * and the cards inside it draw theirs again. */
export const FlatCardContext = createContext(false)
