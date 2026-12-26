import { useState } from "react"
import { Button } from "./Button"

interface ConfirmButtonProps {
  label: string
  /** The label once it asks to be pressed again, such as Confirm. */
  confirmLabel: string
  onConfirm: () => void
  disabled?: boolean
}

/** A destructive action that can't be undone, on a small scope (DESIGN.md → Destructive Actions): the first press turns
 * it into a `danger` Confirm, the second acts, and a click elsewhere turns it back. */
export function ConfirmButton({ label, confirmLabel, onConfirm, disabled }: ConfirmButtonProps) {
  const [confirming, setConfirming] = useState(false)
  return (
    <Button
      size="sm"
      variant={confirming ? "danger" : "secondary"}
      disabled={disabled}
      onBlur={() => setConfirming(false)}
      onClick={() => {
        if (!confirming) {
          setConfirming(true)
          return
        }
        setConfirming(false)
        onConfirm()
      }}
    >
      {confirming ? confirmLabel : label}
    </Button>
  )
}
