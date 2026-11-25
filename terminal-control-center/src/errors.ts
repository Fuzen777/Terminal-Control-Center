import type { RootError } from "./bindings/RootError"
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

function isRootError(error: unknown): error is RootError {
  return typeof error === "object" && error !== null && "kind" in error
}

/** Why a root couldn't be added, changed or removed. */
export function describeRootError(error: unknown): ErrorDescription {
  if (!isRootError(error)) return describeUnexpected(error)
  const messages = strings.roots.errors
  switch (error.kind) {
    case "notAFolder":
      return { message: messages.notAFolder }
    case "alreadyAdded":
      return { message: messages.alreadyAdded(error.root) }
    case "insideRoot":
      return { message: messages.insideRoot(error.root) }
    case "holdsRoot":
      return { message: messages.holdsRoot(error.root) }
    case "unknownRoot":
      return { message: messages.unknownRoot }
    case "notSaved":
      return { message: messages.notSaved, detail: error.detail }
  }
}
