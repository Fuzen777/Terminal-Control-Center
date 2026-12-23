import { useId, useState } from "react"
import { Bookmark } from "lucide-react"
import { keepPreviousData, useQuery } from "@tanstack/react-query"
import type { Entry } from "../bindings/Entry"
import type { EntrySetting } from "../bindings/EntrySetting"
import type { PastRun } from "../bindings/PastRun"
import type { ResolvedVirtualFolder } from "../bindings/ResolvedVirtualFolder"
import { entryCommandLine, entryDetails, queryKeys } from "../api"
import { formatDuration, formatTimeAgo } from "../duration"
import type { ErrorDescription } from "../errors"
import { entryId } from "../places"
import { canRun, runLabel } from "../providers"
import { runStatus } from "../runStatus"
import { strings } from "../strings"
import { Button } from "./Button"
import { Card } from "./Card"
import { EntrySettingsForm } from "./EntrySettingsForm"
import { Field, TextInput } from "./Field"
import { Menu, type MenuItem } from "./Menu"
import { Modal } from "./Modal"
import { RegistryStatusBadge } from "./RegistryStatusBadge"
import { StatusMessage } from "./StatusMessage"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

interface EntryDetailsProps {
  entry: Entry
  /** The entry's name line: "Apps › Tsundoku › Check". */
  title: string
  /** The Arguments field's text as typed; none until it's changed, when it shows the last run's arguments. */
  draft: string | undefined
  onDraftChange: (text: string) => void
  /** Whether clicking Run focuses an existing run tab instead of starting/asking. */
  showRun: boolean
  /** Whether Run was pressed once on an entry that asks first, and now asks to be pressed again. */
  confirming: boolean
  onRun: () => void
  onSetting: (setting: EntrySetting) => void
  onSavePreset: (name: string, args: string) => void
  onRemovePreset: (name: string) => void
  /** A custom command's Edit Command…. */
  onEditCommand: () => void
  onOpenInEditor: () => void
  onRevealInFolder: () => void
  onCopyCommand: () => void
  /** A registry file's Undo Last Apply. */
  onUndoApply: () => void
  virtualFolders: readonly ResolvedVirtualFolder[]
  onManageVirtualFolders: () => void
  /** Why the last action on it failed. */
  failure: ErrorDescription | null
  now: number
}

/** The selected entry, in the details panel: its full description (and a registry file's status), its path and
 * command line, its arguments, what can be done to it, and its last runs. */
export function EntryDetails({
  entry,
  title,
  draft,
  onDraftChange,
  showRun,
  confirming,
  onRun,
  onSetting,
  onSavePreset,
  onRemovePreset,
  onEditCommand,
  onOpenInEditor,
  onRevealInFolder,
  onCopyCommand,
  onUndoApply,
  virtualFolders,
  onManageVirtualFolders,
  failure,
  now,
}: EntryDetailsProps) {
  const id = entryId(entry.key)
  const memberFolders = virtualFolders.filter((folder) => folder.entries.some((key) => entryId(key) === id))
  const argumentsField = useId()
  const details = useQuery({ queryKey: [...queryKeys.entryDetails, id], queryFn: () => entryDetails(entry.key) }).data
  const commandLine = useQuery({
    queryKey: [...queryKeys.commandLine, id, draft ?? null],
    queryFn: () => entryCommandLine(entry.key, draft ?? null),
    placeholderData: keepPreviousData,
    retry: false,
  })
  const argumentsText = draft ?? details?.history.lastArguments ?? ""
  const [namingPreset, setNamingPreset] = useState(false)
  const isCommand = entry.command !== null
  const presetItems: MenuItem[] = [
    ...entry.presets.map((preset) => ({ label: preset.name, onSelect: () => onDraftChange(preset.args) })),
    { label: strings.presets.saveAsPreset, onSelect: () => setNamingPreset(true) },
    ...entry.presets.map((preset) => ({
      label: strings.presets.remove(preset.name),
      danger: true,
      onSelect: () => onRemovePreset(preset.name),
    })),
  ]

  return (
    <Card className="flex flex-col gap-3 py-3">
      <div className="flex items-start gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex min-w-0 items-center gap-2">
            <Tooltip label={title} onlyWhenTruncated className="flex min-w-0">
              <h2 className="truncate text-sm font-semibold">{title}</h2>
            </Tooltip>
            {entry.registryStatus !== null && <RegistryStatusBadge status={entry.registryStatus} />}
          </div>
          {entry.description && (
            <p className="mt-1 text-xs whitespace-pre-line text-fg-secondary select-text">{entry.description}</p>
          )}
        </div>
        {!canRun(entry) ? null : confirming ? (
          <Button variant="danger" size="sm" data-confirm-run onClick={onRun}>
            {strings.entry.confirmRun}
          </Button>
        ) : (
          <Button variant="primary" size="sm" data-confirm-run onClick={onRun}>
            {showRun ? strings.entry.showRun : runLabel(entry)}
          </Button>
        )}
      </div>
      {confirming && <p className="text-xs text-fg-secondary">{strings.entry.pressEnterAgain}</p>}
      {failure && <StatusMessage tone="danger" message={failure.message} detail={failure.detail} />}
      <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1 text-xs">
        <dt className="text-fg-muted">{strings.details.path}</dt>
        <dd className="font-mono break-all select-text">{details?.path ?? entry.key.path}</dd>
        <dt className="text-fg-muted">{strings.details.commandLine}</dt>
        <dd className="font-mono break-all select-text">{commandLine.data ?? ""}</dd>
        <dt className="text-fg-muted">{strings.details.virtualFolders}</dt>
        <dd className="flex flex-wrap items-center gap-1.5">
          {memberFolders.length > 0 ? (
            memberFolders.map((folder) => (
              <span
                key={folder.id}
                className="rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-secondary"
              >
                {folder.name}
              </span>
            ))
          ) : (
            <span className="text-fg-muted">{strings.details.noVirtualFolders}</span>
          )}
          <Button variant="ghost" size="sm" className="h-6! px-2! text-xs" onClick={onManageVirtualFolders}>
            {strings.virtualFolders.manage}
          </Button>
        </dd>
      </dl>
      <div className="flex flex-wrap items-end gap-x-6 gap-y-3">
        {/* `reg import` takes no arguments. */}
        <div className="min-w-64 flex-1" hidden={entry.provider === "registry"}>
          <Field label={strings.details.arguments} hint={strings.details.argumentsHint} htmlFor={argumentsField}>
            <div className="flex items-center gap-1">
              <TextInput
                id={argumentsField}
                value={argumentsText}
                placeholder={strings.details.argumentsPlaceholder}
                onChange={(event) => onDraftChange(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault()
                    onRun()
                  }
                }}
                className="h-7 min-w-0 flex-1 font-mono text-xs"
              />
              {!isCommand && <Menu label={strings.presets.menu} icon={Bookmark} items={presetItems} />}
            </div>
          </Field>
        </div>
        <div className="flex flex-wrap gap-2 pb-5">
          {isCommand ? (
            <Button variant="secondary" size="sm" onClick={onEditCommand}>
              {strings.entry.editCommand}
            </Button>
          ) : (
            <Button variant="secondary" size="sm" onClick={onOpenInEditor}>
              {strings.entry.openInEditor}
            </Button>
          )}
          <Button variant="secondary" size="sm" onClick={onRevealInFolder}>
            {strings.entry.revealInFolder}
          </Button>
          <Button variant="secondary" size="sm" onClick={onCopyCommand}>
            {strings.entry.copyCommand}
          </Button>
          {details?.canUndo && (
            <Button variant="secondary" size="sm" onClick={onUndoApply}>
              {strings.entry.undoLastApply}
            </Button>
          )}
        </div>
      </div>
      <EntrySettingsForm entry={entry} onChange={onSetting} />
      <section className="flex flex-col gap-1">
        <h3 className="text-xs font-semibold text-fg-secondary">{strings.details.lastRuns}</h3>
        {details && details.history.runs.length > 0 ? (
          <ul className="flex flex-col gap-0.5">
            {details.history.runs.map((run) => (
              <PastRunLine key={run.startedAt} run={run} now={now} />
            ))}
          </ul>
        ) : (
          <p className="text-xs text-fg-muted">{strings.details.neverRun}</p>
        )}
      </section>
      {namingPreset && (
        <PresetDialog
          onSave={(name) => {
            setNamingPreset(false)
            onSavePreset(name, argumentsText)
          }}
          onClose={() => setNamingPreset(false)}
        />
      )}
    </Card>
  )
}

/** One past run: how it went, when, how long it took, and its arguments. */
function PastRunLine({ run, now }: { run: PastRun; now: number }) {
  const status = runStatus(run.outcome, run.exitCode)
  const StatusIcon = status.icon
  return (
    <li className="flex items-center gap-2 text-xs text-fg-secondary tabular-nums">
      <StatusIcon size={14} aria-label={status.label} className={classes("shrink-0", status.className)} />
      <Tooltip label={new Date(run.startedAt).toLocaleString()}>
        <span>{formatTimeAgo(run.startedAt, now)}</span>
      </Tooltip>
      {run.durationMs !== null && <span className="text-fg-muted">{formatDuration(run.durationMs)}</span>}
      {run.arguments && (
        <Tooltip label={run.arguments} onlyWhenTruncated className="flex min-w-0">
          <span className="min-w-0 truncate font-mono text-fg-muted">{strings.details.withArguments(run.arguments)}</span>
        </Tooltip>
      )}
    </li>
  )
}

/** Save as Preset…: asks the preset's name; the arguments are the field's. */
function PresetDialog({ onSave, onClose }: { onSave: (name: string) => void; onClose: () => void }) {
  const [name, setName] = useState("")
  const nameField = useId()
  const formId = useId()
  return (
    <Modal
      title={strings.presets.saveAsPresetTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.commands.cancel}
          </Button>
          <Button variant="primary" type="submit" form={formId} disabled={name.trim() === ""}>
            {strings.presets.save}
          </Button>
        </>
      }
    >
      <form
        id={formId}
        className="text-sm"
        onSubmit={(event) => {
          event.preventDefault()
          if (name.trim() !== "") onSave(name.trim())
        }}
      >
        <Field label={strings.presets.name} htmlFor={nameField}>
          <TextInput id={nameField} value={name} onChange={(event) => setName(event.target.value)} />
        </Field>
      </form>
    </Modal>
  )
}
