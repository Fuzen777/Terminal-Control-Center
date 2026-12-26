import { useId, useState, type KeyboardEvent } from "react"
import type { Shortcut } from "../bindings/Shortcut"
import type { ErrorDescription } from "../errors"
import { pressedShortcut, shortcutKeys } from "../shortcuts"
import { strings } from "../strings"
import { Button } from "./Button"
import { TextInput } from "./Field"
import { StatusMessage } from "./StatusMessage"

interface ShortcutFieldProps {
  shortcut: Shortcut | null
  /** Registers the keys, or none; resolves to whether the app took them. */
  onChange: (shortcut: Shortcut | null) => Promise<boolean>
  /** Why the last keys were refused. */
  error: ErrorDescription | null
  /** Its label, for screen readers: the caller shows its own. */
  label: string
}

/** The modifiers down during a key event, by name. */
function heldModifiers(event: KeyboardEvent<HTMLInputElement>): string[] {
  const { keys } = strings.background
  const held: [boolean, string][] = [
    [event.ctrlKey, keys.ctrl],
    [event.altKey, keys.alt],
    [event.shiftKey, keys.shift],
    [event.metaKey, keys.win],
  ]
  return held.filter(([down]) => down).map(([, name]) => name)
}

/**
 * The global shortcut: a field that, while focused, reads the next key press by virtual key (AGENTS.md → Rules) and
 * hands it to the app, which says whether it can be one. Escape leaves it as it was; Clear removes it.
 */
export function ShortcutField({ shortcut, onChange, error, label }: ShortcutFieldProps) {
  const id = useId()
  const [held, setHeld] = useState<string[] | null>(null)
  const [capturing, setCapturing] = useState(false)
  const [saving, setSaving] = useState(false)

  const onKeyDown = async (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Tab") return
    event.preventDefault()
    event.stopPropagation()
    if (event.key === "Escape" && !event.ctrlKey && !event.altKey && !event.shiftKey && !event.metaKey) {
      event.currentTarget.blur()
      return
    }
    const pressed = pressedShortcut(event)
    if (pressed === null) {
      // Only modifiers so far: they show as they're held.
      setHeld(heldModifiers(event))
      return
    }
    const field = event.currentTarget
    setSaving(true)
    const taken = await onChange(pressed)
    setSaving(false)
    setHeld(null)
    if (taken) field.blur()
  }

  const written = shortcut ? shortcutKeys(shortcut).join("+") : ""
  const shown = capturing ? (held ?? []).join("+") : written

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2">
        <label htmlFor={id} className="sr-only">
          {label}
        </label>
        <TextInput
          id={id}
          readOnly
          value={shown}
          placeholder={capturing ? strings.background.pressKeys : strings.background.noShortcut}
          aria-busy={saving}
          onFocus={() => setCapturing(true)}
          onBlur={() => {
            setCapturing(false)
            setHeld(null)
          }}
          onKeyDown={(event) => void onKeyDown(event)}
          onKeyUp={(event) => setHeld(heldModifiers(event))}
          className="h-7 w-56 cursor-pointer text-xs caret-transparent"
        />
        {shortcut && (
          <Button size="sm" variant="ghost" onClick={() => void onChange(null)}>
            {strings.background.clearShortcut}
          </Button>
        )}
      </div>
      {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
    </div>
  )
}
