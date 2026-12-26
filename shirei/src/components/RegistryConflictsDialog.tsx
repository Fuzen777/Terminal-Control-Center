import type { RegistryConflict } from "../bindings/RegistryConflict"
import { strings } from "../strings"
import { Button } from "./Button"
import { Modal } from "./Modal"

interface RegistryConflictsDialogProps {
  /** The registry file's name line. */
  title: string
  conflicts: readonly RegistryConflict[]
  onUndo: () => void
  onClose: () => void
}

/** Before an undo that would overwrite what changed since the apply: lists each key and value with what it holds now,
 * with Undo Anyway and Cancel. */
export function RegistryConflictsDialog({ title, conflicts, onUndo, onClose }: RegistryConflictsDialogProps) {
  const texts = strings.registry.conflicts
  return (
    <Modal
      title={texts.title}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {texts.cancel}
          </Button>
          <Button variant="danger" onClick={onUndo}>
            {texts.undoAnyway}
          </Button>
        </>
      }
    >
      <p className="text-sm text-fg-secondary">{texts.body(title)}</p>
      <ul className="flex flex-col gap-2">
        {conflicts.map((conflict, index) => (
          <li key={index} className="flex flex-col gap-0.5 rounded-md border border-line bg-card px-3 py-2 text-xs">
            <span className="font-mono break-all text-fg-muted select-text">{conflict.key}</span>
            <span className="flex flex-wrap items-baseline gap-x-2">
              <span className="font-medium text-fg">
                {conflict.value === null ? texts.key : conflict.value || texts.defaultValue}
              </span>
              <span className="font-mono break-all text-fg-secondary select-text">
                {conflict.exists ? (conflict.data ?? texts.present) : texts.missing}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </Modal>
  )
}
