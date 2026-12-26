import { useCallback, useEffect, useRef, useState } from "react"
import type { NotificationInput } from "@fuzen/ui/core"
import { onRegistryChanged, registryUndoConflicts } from "./api"
import type { Entry } from "./bindings/Entry"
import type { RegistryConflict } from "./bindings/RegistryConflict"
import { describeEntryError } from "./errors"
import { entryId } from "./places"
import { entryTitle } from "./search"
import { strings } from "./strings"

/** How long the toast after an apply offers Undo. */
const APPLIED_TOAST_MS = 10_000

/** An undo waiting on the user: what it would overwrite. */
export interface PendingUndo {
  entry: Entry
  conflicts: RegistryConflict[]
}

interface RegistryUndoOptions {
  /** Every entry, to name the registry file a change is about. */
  entries: readonly Entry[]
  /** Starts the undo of the entry's latest import. */
  startUndo: (entry: Entry) => Promise<void>
  showToast: (input: NotificationInput) => void
}

/**
 * Registry files' Undo: the toast after each apply (Undo, for ten seconds) and after each undo, and Undo itself, which
 * first asks the app what changed since the apply. When something did, the undo waits in `pending` for the dialog's
 * Undo Anyway (`confirm`) or Cancel (`cancel`).
 */
export function useRegistryUndo({ entries, startUndo, showToast }: RegistryUndoOptions) {
  const [pending, setPending] = useState<PendingUndo | null>(null)

  /** Undoes the entry's latest import, or asks first when that overwrites later changes. Fails with an `EntryError`. */
  const undoApply = useCallback(
    async (entry: Entry) => {
      const conflicts = await registryUndoConflicts(entry.key)
      if (conflicts.length > 0) {
        setPending({ entry, conflicts })
        return
      }
      await startUndo(entry)
    },
    [startUndo],
  )

  // The listener outlives renders: it reads the latest entries and Undo through these.
  const latest = useRef({ entries, undoApply, showToast })
  useEffect(() => {
    latest.current = { entries, undoApply, showToast }
  })

  useEffect(() => {
    const listening = onRegistryChanged((change) => {
      // A failed import or undo says so in its tab.
      if (!change.succeeded) return
      const { entries: current, undoApply: undo, showToast: show } = latest.current
      const entry = current.find((candidate) => entryId(candidate.key) === entryId(change.entry))
      if (!entry) return
      const title = entryTitle(entry)
      if (change.action === "undone") {
        show({ tone: "success", title: strings.registry.undone(title) })
        return
      }
      show({
        tone: "success",
        title: strings.registry.applied(title),
        action: change.canUndo
          ? {
              label: strings.undoToast.undo,
              onClick: () => undo(entry),
              describeError: (error) => {
                const { message, detail } = describeEntryError(error)
                return { title: message, detail }
              },
            }
          : undefined,
        ttlMs: APPLIED_TOAST_MS,
      })
    })
    return () => void listening.then((unlisten) => unlisten())
  }, [])

  /** Undo Anyway: undoes despite the changes. A failure says why in a toast. */
  const confirm = useCallback(() => {
    if (!pending) return
    setPending(null)
    startUndo(pending.entry).catch((error: unknown) => {
      const { message, detail } = describeEntryError(error)
      showToast({ tone: "error", title: message, detail })
    })
  }, [pending, startUndo, showToast])

  const cancel = useCallback(() => setPending(null), [])

  return { undoApply, pending, confirm, cancel }
}
