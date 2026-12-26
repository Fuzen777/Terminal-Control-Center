import type { MouseEvent } from "react"
import { PanelBottom, Play, Star } from "lucide-react"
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

interface EntryCardProps {
  entry: Entry
  visual: EntryVisual
  id: string
  selected: boolean
  showPlace: boolean
  showRun: boolean
  confirming: boolean
  now: number
  onSelect: () => void
  onRun: () => void
  onToggleFavorite: () => void
  onContextMenu: (event: MouseEvent) => void
}

/** Detailed card used in Cards view mode: 40 px resolved icon, star and Run actions, optional place breadcrumb,
 * truncated title, 1-line summary, and a footer with script type or registry badge plus last run. */
export function EntryCard({
  entry,
  visual,
  id,
  selected,
  showPlace,
  showRun,
  confirming,
  now,
  onSelect,
  onRun,
  onToggleFavorite,
  onContextMenu,
}: EntryCardProps) {
  const place = entryPlace(entry).join(strings.places.separator)
  return (
    <li
      id={id}
      role="option"
      aria-selected={selected}
      onClick={onSelect}
      onDoubleClick={onRun}
      onContextMenu={onContextMenu}
      className={classes(
        "group flex cursor-default flex-col gap-2.5 rounded-lg border p-3 transition-colors",
        selected
          ? "border-accent-tint-border bg-input-hover"
          : "border-line bg-card hover:border-line-strong hover:bg-input",
      )}
    >
      <div className="flex items-start justify-between gap-2">
        <EntryIcon
          icon={visual.primary}
          subBadge={visual.subBadge}
          fallbackIcon={providerDefaultIcon(entry.provider)}
          provider={entry.provider}
          size="md"
          tooltip={providerLabel(entry.provider)}
          className={entry.hidden ? "opacity-50" : undefined}
        />
        <div className="flex shrink-0 items-center gap-1">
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
              entry.favorite
                ? "text-accent hover:text-accent-hover"
                : "opacity-0 group-hover:opacity-100 focus-visible:opacity-100",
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
              onDoubleClick={(event) => event.stopPropagation()}
            />
          )}
        </div>
      </div>

      <div className={classes("min-w-0 flex-1", entry.hidden && "opacity-50")}>
        {showPlace && place !== "" && (
          <Tooltip label={place} onlyWhenTruncated className="flex max-w-full min-w-0">
            <p className="truncate text-xs text-fg-secondary">{place}</p>
          </Tooltip>
        )}
        <Tooltip label={entry.name} onlyWhenTruncated className="flex max-w-full min-w-0">
          <p className="truncate text-sm font-medium text-fg">{entry.name}</p>
        </Tooltip>
        <Tooltip
          label={entry.description !== entry.summary ? entry.description : ""}
          className="flex max-w-full min-w-0"
        >
          <p className="mt-0.5 min-h-4 truncate text-xs text-fg-muted">{entry.summary}</p>
        </Tooltip>
      </div>

      <div className="flex items-center justify-between gap-2 border-t border-line pt-1.5 text-xs">
        {entry.registryStatus !== null ? (
          <RegistryStatusBadge status={entry.registryStatus} />
        ) : (
          <span className="truncate text-fg-muted">{providerLabel(entry.provider)}</span>
        )}
        <CardLastRun entry={entry} now={now} />
      </div>
    </li>
  )
}

function CardLastRun({ entry, now }: { entry: Entry; now: number }) {
  const run = entry.lastRun
  if (!run) return null
  const status = runStatus(run.outcome, run.exitCode)
  const StatusIcon = status.icon
  const when = formatTimeAgo(run.startedAt, now)
  return (
    <Tooltip label={`${strings.entries.lastRun(status.label, when)}\n${strings.entries.runCount(entry.runCount)}`}>
      <span className="flex shrink-0 items-center gap-1 text-xs text-fg-muted tabular-nums">
        <StatusIcon size={13} aria-label={status.label} className={classes("shrink-0", status.className)} />
        {when}
      </span>
    </Tooltip>
  )
}
