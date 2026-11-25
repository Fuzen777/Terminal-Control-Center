import { strings } from "./strings"

/** A failure as the UI says it (`components/StatusMessage.tsx`): a sentence, and its technical cause. */
export interface ErrorDescription {
  message: string
  /** The technical cause, shown smaller under the message. */
  detail?: string
}

/** A failure nothing more specific describes. */
export function describeUnexpected(error: unknown): ErrorDescription {
  return { message: strings.errors.unexpected, detail: String(error) }
}
