import type { MouseEvent } from "react"
import { Play, PanelBottom, Star } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import { formatTimeAgo } from "../duration"
import { type EntryVisual, providerDefaultIcon } from "../icons"
import { canRun, providerLabel, runLabel } from "../providers"
import { runStatus } from "../runStatus"
import { entryPlace } from "../search"
import { strings } from "../strings"
import { Button } from "./Button"
import { EntryIcon } from "./EntryIcon"
import { IconButton } from "./IconButton"
import { RegistryStatusBadge } from "./RegistryStatusBadge"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

interface EntryRowProps {
  entry: Entry
  visual: EntryVisual
  /** Its id in the list, which the list names as its selected option. */
  id: string
  selected: boolean
  /** Whether clicking Run focuses an existing run tab instead of starting/asking. */
  showRun: boolean
  /** Whether Run was pressed once on an entry that asks first, and now asks to be pressed again. */
  confirming: boolean
  /** The current time, for "3 min ago". */
  now: number
  onSelect: () => void
  onRun: () => void
  onToggleFavorite: () => void
  onContextMenu: (event: MouseEvent) => void
}

/** An entry in the list: its type's icon, where it sits then its name, and its summary, each cut short to one line,
 * then a registry file's status, its last run, its favorite star and Run (Apply for a registry file, none for one with
 * nothing to apply). The full name and the full description are their hover texts. A click selects it, a double-click
 * runs it. A hidden entry, shown with Show Hidden, is dimmed. */
export function EntryRow({
  entry,
  visual,
  id,
  selected,
  showRun,
  confirming,
  now,
  onSelect,
  onRun,
  onToggleFavorite,
  onContextMenu,
}: EntryRowProps) {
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
        "group flex cursor-default items-center gap-3 rounded-md px-3 py-1.5 transition-colors",
        selected ? "bg-input-hover" : "hover:bg-input",
      )}
    >
      <EntryIcon
        icon={visual.primary}
        subBadge={visual.subBadge}
        fallbackIcon={providerDefaultIcon(entry.provider)}
        provider={entry.provider}
        size="sm"
        tooltip={providerLabel(entry.provider)}
        className={entry.hidden ? "opacity-50" : undefined}
      />
      <div className={classes("min-w-0 flex-1", entry.hidden && "opacity-50")}>
        <Tooltip label={prefix + entry.name} onlyWhenTruncated className="flex max-w-full min-w-0">
          <p className="truncate text-sm">
            <span className="text-fg-secondary">{prefix}</span>
            <span className="text-fg">{entry.name}</span>
          </p>
        </Tooltip>
        {/* Kept when empty, so every row is the same height. The full description, when there's more of it. */}
        <Tooltip
          label={entry.description !== entry.summary ? entry.description : ""}
          className="flex max-w-full min-w-0"
        >
          <p className="min-h-4 truncate text-xs text-fg-muted">{entry.summary}</p>
        </Tooltip>
      </div>
      {entry.registryStatus !== null && <RegistryStatusBadge status={entry.registryStatus} />}
      <LastRun entry={entry} now={now} />
      <IconButton
        label={entry.favorite ? strings.entry.removeFromFavorites : strings.entry.addToFavorites}
        icon={Star}
        filled={entry.favorite}
        aria-pressed={entry.favorite}
        onClick={(event) => {
          event.stopPropagation()
          onToggleFavorite()
        }}
        onDoubleClick={(event) => event.stopPropagation()}
        className={classes(
          entry.favorite ? "text-accent hover:text-accent-hover" : "opacity-0 group-hover:opacity-100 focus-visible:opacity-100",
        )}
      />
      {!canRun(entry) ? null : confirming ? (
        <Button
          variant="danger"
          size="sm"
          data-confirm-run
          onClick={(event) => {
            event.stopPropagation()
            onRun()
          }}
          onDoubleClick={(event) => event.stopPropagation()}
        >
          {strings.entry.confirmRun}
        </Button>
      ) : (
        <IconButton
          label={showRun ? strings.entry.showRun : runLabel(entry)}
          icon={showRun ? PanelBottom : Play}
          data-confirm-run
          onClick={(event) => {
            event.stopPropagation()
            onSelect()
            onRun()
          }}
          // A double-click on the button is two runs at most, which the second shows: never a third.
          onDoubleClick={(event) => event.stopPropagation()}
        />
      )}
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
    <Tooltip label={`${strings.entries.lastRun(status.label, when)}\n${strings.entries.runCount(entry.runCount)}`}>
      <span className="flex shrink-0 items-center gap-1.5 text-xs text-fg-muted tabular-nums">
        <StatusIcon size={14} aria-label={status.label} className={classes("shrink-0", status.className)} />
        {when}
      </span>
    </Tooltip>
  )
}
