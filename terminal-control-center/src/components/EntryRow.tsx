import type { MouseEvent } from "react"
import { Play, PanelBottom } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import { formatTimeAgo } from "../duration"
import { providerIcons, providerLabel } from "../providers"
import { runStatus } from "../runStatus"
import { entryPlace } from "../search"
import { strings } from "../strings"
import { IconButton } from "./IconButton"
import { classes } from "./styles"

interface EntryRowProps {
  entry: Entry
  /** Its id in the list, which the list names as its selected option. */
  id: string
  selected: boolean
  /** Whether a run of it is in progress: Run then shows that run's tab. */
  running: boolean
  /** The current time, for "3 min ago". */
  now: number
  onSelect: () => void
  onRun: () => void
  onContextMenu: (event: MouseEvent) => void
}

/** An entry in the list: its type's icon, where it sits then its name, and its summary, each cut short to one line,
 * then its last run and Run. The full name and the full description are their hover texts. A click selects it, a
 * double-click runs it. */
export function EntryRow({ entry, id, selected, running, now, onSelect, onRun, onContextMenu }: EntryRowProps) {
  const Icon = providerIcons[entry.provider]
  const place = entryPlace(entry)
  const prefix = place.length > 0 ? place.join(strings.places.separator) + strings.places.separator : ""
  return (
    <li
      id={id}
      role="option"
      aria-selected={selected}
      onClick={onSelect}
      onDoubleClick={onRun}
      onContextMenu={onContextMenu}
      className={classes(
        "flex cursor-default items-center gap-3 rounded-md px-3 py-1.5 transition-colors",
        selected ? "bg-input-hover" : "hover:bg-input",
      )}
    >
      <span title={providerLabel(entry.provider)} className="shrink-0 text-fg-muted">
        <Icon size={16} aria-label={providerLabel(entry.provider)} />
      </span>
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm" title={prefix + entry.name}>
          <span className="text-fg-secondary">{prefix}</span>
          <span className="text-fg">{entry.name}</span>
        </p>
        {/* Kept when empty, so every row is the same height. */}
        <p className="min-h-4 truncate text-xs text-fg-muted" title={entry.description || undefined}>
          {entry.summary}
        </p>
      </div>
      <LastRun entry={entry} now={now} />
      <IconButton
        label={running ? strings.entry.showRun : strings.entry.run}
        icon={running ? PanelBottom : Play}
        onClick={(event) => {
          event.stopPropagation()
          onSelect()
          onRun()
        }}
        // A double-click on the button is two runs at most, which the second shows: never a third.
        onDoubleClick={(event) => event.stopPropagation()}
      />
    </li>
  )
}

/** How the entry's latest run went and when, or nothing when it never ran. */
function LastRun({ entry, now }: { entry: Entry; now: number }) {
  const run = entry.lastRun
  if (!run) return null
  const status = runStatus(run.outcome, run.exitCode)
  const StatusIcon = status.icon
  const when = formatTimeAgo(run.startedAt, now)
  return (
    <span
      title={`${strings.entries.lastRun(status.label, when)}\n${strings.entries.runCount(entry.runCount)}`}
      className="flex shrink-0 items-center gap-1.5 text-xs text-fg-muted tabular-nums"
    >
      <StatusIcon size={14} aria-label={status.label} className={classes("shrink-0", status.className)} />
      {when}
    </span>
  )
}
