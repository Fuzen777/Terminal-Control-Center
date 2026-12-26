import { useId, useState } from "react"
import type { Entry } from "../bindings/Entry"
import type { EntrySetting } from "../bindings/EntrySetting"
import type { ProviderId } from "../bindings/ProviderId"
import type { ResolvedIcon } from "../bindings/ResolvedIcon"
import type { RunMode } from "../bindings/RunMode"
import { formatIconSource } from "../icons"
import { strings } from "../strings"
import { Button } from "./Button"
import { EntryIcon } from "./EntryIcon"
import { Checkbox, TextInput } from "./Field"
import { SegmentedControl } from "./SegmentedControl"
import { Tooltip } from "./Tooltip"

/** The run modes, in their segmented control's order. */
const RUN_MODES: readonly RunMode[] = ["terminal", "detached", "elevated"]

/** Why a run mode can't be picked for an entry of `provider`, as its hover text; none when it can. An AutoHotkey
 * script only ever opens through its file association, with no terminal; a registry file's import is always watched to
 * its end, for its snapshot and its Undo. */
function unavailableMode(mode: RunMode, provider: ProviderId): string | undefined {
  if (provider === "autoHotkey" && mode !== "detached") return strings.entrySettings.notForThisType
  if (provider === "registry" && mode === "detached") return strings.entrySettings.notForThisType
  return undefined
}

/** The types whose Interpreter can be set. */
const WITH_INTERPRETER = ["powerShell", "python"] as const

type TypeWithInterpreter = (typeof WITH_INTERPRETER)[number]

function hasInterpreter(provider: ProviderId): provider is TypeWithInterpreter {
  return (WITH_INTERPRETER as readonly ProviderId[]).includes(provider)
}

interface EntrySettingsFormProps {
  entry: Entry
  /** The resolved icon currently shown for the entry. */
  currentIcon?: ResolvedIcon
  onChangeIcon?: () => void
  onResetIcon?: () => void
  /** Saves one setting in the entry's root config. */
  onChange: (setting: EntrySetting) => void
  /** Hides the section heading when embedded inside a collapsible accordion header. */
  hideTitle?: boolean
}

/** The selected entry's settings, each saved the moment it changes; a text field, when it's left. A custom command's
 * name, description and folder are its dialog's (Edit Command…). */
export function EntrySettingsForm({
  entry,
  currentIcon,
  onChangeIcon,
  onResetIcon,
  onChange,
  hideTitle = false,
}: EntrySettingsFormProps) {
  const { settings } = entry
  const isCommand = entry.command !== null
  const text = (value: string) => (value.trim() === "" ? null : value.trim())
  return (
    <section className="flex flex-col gap-2">
      {!hideTitle && <h3 className="text-xs font-semibold text-fg-secondary">{strings.entrySettings.title}</h3>}
      <div className="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-3 gap-y-2 text-xs">
        {currentIcon && onChangeIcon && (
          <>
            <span className="text-fg-muted">{strings.entrySettings.icon}</span>
            <div className="flex items-center justify-between gap-2">
              <div className="flex min-w-0 items-center gap-2">
                <EntryIcon icon={currentIcon} provider={entry.provider} size="sm" />
                <span className="truncate text-fg-secondary">{formatIconSource(currentIcon)}</span>
              </div>
              <div className="flex shrink-0 items-center gap-1">
                {entry.customIcon && onResetIcon && (
                  <Button variant="ghost" size="sm" type="button" onClick={onResetIcon}>
                    {strings.entrySettings.resetIcon}
                  </Button>
                )}
                <Button variant="secondary" size="sm" type="button" onClick={onChangeIcon}>
                  {strings.entrySettings.changeIcon}
                </Button>
              </div>
            </div>
          </>
        )}
        {!isCommand && (
          <>
            <SavedTextField
              label={strings.entrySettings.displayName}
              value={settings.name ?? ""}
              placeholder={settings.name === null ? entry.name : ""}
              onSave={(value) => onChange({ kind: "name", value: text(value) })}
            />
            <SavedTextField
              label={strings.entrySettings.description}
              value={settings.description ?? ""}
              placeholder={strings.entrySettings.descriptionPlaceholder}
              onSave={(value) => onChange({ kind: "description", value: text(value) })}
            />
            <SavedTextField
              label={strings.entrySettings.workingFolder}
              hint={strings.entrySettings.workingFolderHint}
              value={settings.folder ?? ""}
              placeholder={strings.entrySettings.workingFolderPlaceholder}
              monospace
              onSave={(value) => onChange({ kind: "folder", value: text(value) })}
            />
            {hasInterpreter(entry.provider) && (
              <SavedTextField
                label={strings.entrySettings.interpreter}
                hint={strings.entrySettings.interpreterHints[entry.provider]}
                value={settings.interpreter ?? ""}
                placeholder={strings.entrySettings.interpreterPlaceholders[entry.provider]}
                monospace
                onSave={(value) => onChange({ kind: "interpreter", value: text(value) })}
              />
            )}
          </>
        )}
        <div className="col-span-2 flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5">
          <span className="text-fg-muted">{strings.entrySettings.runMode}</span>
          <SegmentedControl
            label={strings.entrySettings.runMode}
            options={RUN_MODES.map((value) => {
              const unavailable = unavailableMode(value, entry.provider)
              return {
                value,
                label: strings.entrySettings.modes[value],
                hint: unavailable,
                disabled: unavailable !== undefined,
              }
            })}
            value={entry.mode}
            onChange={(mode) => onChange({ kind: "mode", value: mode })}
          />
        </div>
      </div>
      <div className="flex flex-wrap gap-x-6 gap-y-2 text-xs">
        <Checkbox
          label={strings.entrySettings.confirm}
          checked={entry.confirm}
          onChange={(on) => onChange({ kind: "confirm", value: on })}
        />
        <Tooltip label={strings.entrySettings.ongoingHint}>
          <Checkbox
            label={strings.entrySettings.ongoing}
            checked={entry.ongoing}
            onChange={(on) => onChange({ kind: "ongoing", value: on })}
          />
        </Tooltip>
        <Checkbox
          label={strings.entrySettings.hidden}
          checked={entry.hidden}
          onChange={(on) => onChange({ kind: "hidden", value: on })}
        />
      </div>
    </section>
  )
}

interface SavedTextFieldProps {
  label: string
  value: string
  placeholder: string
  hint?: string
  monospace?: boolean
  onSave: (value: string) => void
}

/** A label and a text field saved when it's left or on Enter, and put back on Escape. It follows a value saved
 * elsewhere (a hand edit of the config). */
function SavedTextField({ label, value, placeholder, hint, monospace = false, onSave }: SavedTextFieldProps) {
  const id = useId()
  const [typed, setTyped] = useState(value)
  const [saved, setSaved] = useState(value)
  if (saved !== value) {
    setSaved(value)
    setTyped(value)
  }
  return (
    <>
      <label htmlFor={id} className="text-fg-muted">
        {label}
      </label>
      <Tooltip label={hint ?? ""} className="flex w-full min-w-0">
        <TextInput
          id={id}
          value={typed}
          placeholder={placeholder}
          onChange={(event) => setTyped(event.target.value)}
          onBlur={() => {
            if (typed.trim() !== value.trim()) onSave(typed)
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur()
            if (event.key === "Escape" && typed !== value) {
              event.stopPropagation()
              setTyped(value)
            }
          }}
          className={monospace ? "h-7 w-full flex-1 font-mono text-xs" : "h-7 w-full flex-1 text-xs"}
        />
      </Tooltip>
    </>
  )
}
