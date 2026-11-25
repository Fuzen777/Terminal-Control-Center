import { useId } from "react"
import { keepPreviousData, useQuery } from "@tanstack/react-query"
import type { Entry } from "../bindings/Entry"
import type { PastRun } from "../bindings/PastRun"
import { entryCommandLine, entryDetails, queryKeys } from "../api"
import { formatDuration, formatTimeAgo } from "../duration"
import type { ErrorDescription } from "../errors"
import { entryId } from "../places"
import { runStatus } from "../runStatus"
import { strings } from "../strings"
import { Button } from "./Button"
import { Card } from "./Card"
import { Field, TextInput } from "./Field"
import { StatusMessage } from "./StatusMessage"
import { classes } from "./styles"

interface EntryDetailsProps {
  entry: Entry
  /** The entry's name line: "Apps › Tsundoku › Check". */
  title: string
  /** The Arguments field's text as typed; none until it's changed, when it shows the last run's arguments. */
  draft: string | undefined
  onDraftChange: (text: string) => void
  /** Whether a run of it is in progress: Run then shows that run's tab. */
  running: boolean
  onRun: () => void
  onOpenInEditor: () => void
  onRevealInFolder: () => void
  onCopyCommand: () => void
  /** Why the last action on it failed. */
  failure: ErrorDescription | null
  now: number
}

/** The selected entry, in the details panel: its full description, its path and command line, its arguments, what can
 * be done to it, and its last runs. */
export function EntryDetails({
  entry,
  title,
  draft,
  onDraftChange,
  running,
  onRun,
  onOpenInEditor,
  onRevealInFolder,
  onCopyCommand,
  failure,
  now,
}: EntryDetailsProps) {
  const id = entryId(entry.key)
  const argumentsField = useId()
  const details = useQuery({ queryKey: [...queryKeys.entryDetails, id], queryFn: () => entryDetails(entry.key) }).data
  const commandLine = useQuery({
    queryKey: [...queryKeys.commandLine, id, draft ?? null],
    queryFn: () => entryCommandLine(entry.key, draft ?? null),
    placeholderData: keepPreviousData,
    retry: false,
  })
  const argumentsText = draft ?? details?.history.lastArguments ?? ""

  return (
    <Card className="flex flex-col gap-3 py-3">
      <div className="flex items-start gap-3">
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-sm font-semibold" title={title}>
            {title}
          </h2>
          {entry.description && (
            <p className="mt-1 text-xs whitespace-pre-line text-fg-secondary select-text">{entry.description}</p>
          )}
        </div>
        <Button variant="primary" size="sm" onClick={onRun}>
          {running ? strings.entry.showRun : strings.entry.run}
        </Button>
      </div>
      {failure && <StatusMessage tone="danger" message={failure.message} detail={failure.detail} />}
      <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1 text-xs">
        <dt className="text-fg-muted">{strings.details.path}</dt>
        <dd className="font-mono break-all select-text">{details?.path ?? entry.key.path}</dd>
        <dt className="text-fg-muted">{strings.details.commandLine}</dt>
        <dd className="font-mono break-all select-text">{commandLine.data ?? ""}</dd>
      </dl>
      <div className="flex flex-wrap items-end gap-x-6 gap-y-3">
        <div className="min-w-64 flex-1">
          <Field label={strings.details.arguments} hint={strings.details.argumentsHint} htmlFor={argumentsField}>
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
              className="h-7 font-mono text-xs"
            />
          </Field>
        </div>
        <div className="flex flex-wrap gap-2 pb-5">
          <Button variant="secondary" size="sm" onClick={onOpenInEditor}>
            {strings.entry.openInEditor}
          </Button>
          <Button variant="secondary" size="sm" onClick={onRevealInFolder}>
            {strings.entry.revealInFolder}
          </Button>
          <Button variant="secondary" size="sm" onClick={onCopyCommand}>
            {strings.entry.copyCommand}
          </Button>
        </div>
      </div>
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
      <span title={new Date(run.startedAt).toLocaleString()}>{formatTimeAgo(run.startedAt, now)}</span>
      {run.durationMs !== null && <span className="text-fg-muted">{formatDuration(run.durationMs)}</span>}
      {run.arguments && (
        <span className="min-w-0 truncate font-mono text-fg-muted" title={run.arguments}>
          {strings.details.withArguments(run.arguments)}
        </span>
      )}
    </li>
  )
}
