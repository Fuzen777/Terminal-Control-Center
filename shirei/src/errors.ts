import type { ConfigWriteError } from "./bindings/ConfigWriteError"
import type { EntryError } from "./bindings/EntryError"
import type { IconError } from "./bindings/IconError"
import type { RootError } from "./bindings/RootError"
import type { ShortcutError } from "./bindings/ShortcutError"
import type { VirtualFolderError } from "./bindings/VirtualFolderError"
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

/** Whether a command failed with one of the app's tagged errors. */
function isTagged<Error extends { kind: string }>(error: unknown): error is Error {
  return typeof error === "object" && error !== null && "kind" in error
}

/** Why a root couldn't be added, changed or removed. */
export function describeRootError(error: unknown): ErrorDescription {
  if (!isTagged<RootError>(error)) return describeUnexpected(error)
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

/** Why an entry couldn't run or be opened. */
export function describeEntryError(error: unknown): ErrorDescription {
  if (!isTagged<EntryError>(error)) return describeUnexpected(error)
  const messages = strings.entry.errors
  switch (error.kind) {
    case "unknownEntry":
      return { message: messages.unknownEntry }
    case "unsafeName":
      return { message: messages.unsafeName(error.name, error.character) }
    case "missingProgram":
      return { message: messages.missingProgram(error.program) }
    case "notStarted":
      return { message: messages.notStarted, detail: error.detail }
    case "notOpened":
      return { message: messages.notOpened, detail: error.detail }
    case "nothingToUndo":
      return { message: messages.nothingToUndo }
  }
}

/** Why a change to a root's config wasn't saved. */
export function describeConfigError(error: unknown): ErrorDescription {
  if (!isTagged<ConfigWriteError>(error)) return describeUnexpected(error)
  const messages = strings.config.errors
  switch (error.kind) {
    case "broken":
      return { message: messages.broken, detail: strings.config.whereBroken(error.path, error.line, error.message) }
    case "nameTaken":
      return { message: messages.nameTaken(error.name) }
    case "missing":
      return { message: messages.missing(error.name) }
    case "emptyName":
      return { message: messages.emptyName }
    case "emptyCommand":
      return { message: messages.emptyCommand }
    case "unknownRoot":
      return { message: strings.roots.errors.unknownRoot }
    case "unknownEntry":
      return { message: strings.entry.errors.unknownEntry }
    case "bothExist":
      return { message: messages.bothExist }
    case "notSaved":
      return { message: messages.notSaved, detail: error.detail }
  }
}

/** Why a shortcut couldn't be used. */
export function describeShortcutError(error: unknown): ErrorDescription {
  if (!isTagged<ShortcutError>(error)) return describeUnexpected(error)
  const messages = strings.background.errors
  switch (error.kind) {
    case "unsupportedKey":
      return { message: messages.unsupportedKey }
    case "needsModifier":
      return { message: messages.needsModifier }
    case "altGr":
      return { message: messages.altGr }
    case "taken":
      return { message: messages.taken }
    case "notSaved":
      return { message: messages.notSaved, detail: error.detail }
  }
}

/** Why a virtual folder couldn't be created, changed, deleted or updated with an entry. */
export function describeVirtualFolderError(error: unknown): ErrorDescription {
  if (!isTagged<VirtualFolderError>(error)) return describeUnexpected(error)
  const messages = strings.virtualFolders.errors
  switch (error.kind) {
    case "emptyName":
      return { message: messages.emptyName }
    case "nameTaken":
      return { message: messages.nameTaken(error.name) }
    case "invalidPattern":
      return { message: messages.invalidPattern(error.pattern), detail: error.detail }
    case "unknownFolder":
      return { message: messages.unknownFolder }
    case "notSaved":
      return { message: messages.notSaved, detail: error.detail }
  }
}

/** Why an icon couldn't be imported or extracted. */
export function describeIconError(error: unknown): ErrorDescription {
  if (!isTagged<IconError>(error)) return describeUnexpected(error)
  const messages = strings.icons.errors
  switch (error.kind) {
    case "unsupportedFormat":
      return { message: messages.unsupportedFormat }
    case "tooLarge":
      return { message: messages.tooLarge(error.maxBytes) }
    case "notFound":
      return { message: messages.notFound }
    case "noIconInFile":
      return { message: messages.noIconInFile }
    case "outsideRoot":
      return { message: messages.outsideRoot }
    case "io":
      return { message: messages.io, detail: error.detail }
  }
}
