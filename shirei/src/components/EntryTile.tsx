import type { MouseEvent } from "react"
import { PanelBottom, Play, Star } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import { formatTimeAgo } from "../duration"
import { type EntryVisual, providerDefaultIcon } from "../icons"
import { canRun, providerLabel, runLabel } from "../providers"
import { runStatus } from "../runStatus"
import { entryTitle } from "../search"
import { strings } from "../strings"
import { Button } from "./Button"
import { EntryIcon } from "./EntryIcon"
import { IconButton } from "./IconButton"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

interface EntryTileProps {
  entry: Entry
  visual: EntryVisual
  id: string
  selected: boolean
  showRun: boolean
  confirming: boolean
  now: number
  onSelect: () => void
  onRun: () => void
  onToggleFavorite: () => void
  onContextMenu: (event: MouseEvent) => void
}

/** Dense Stream Deck-style launcher tile used in Tiles view mode: centered 48 px icon, concise 1–2 line title,
 * compact status dot + script type label, top-left favorite star, and top-right hover Run button. */
export function EntryTile({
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
}: EntryTileProps) {
  const fullTitle = entryTitle(entry)
  const run = entry.lastRun
  const status = run ? runStatus(run.outcome, run.exitCode) : null
  const StatusIcon = status?.icon

  return (
    <li
      id={id}
      role="option"
      aria-selected={selected}
      onClick={onSelect}
      onDoubleClick={onRun}
      onContextMenu={onContextMenu}
      className={classes(
        "group relative flex cursor-default flex-col items-center gap-2 rounded-lg border px-2.5 pt-3 pb-2.5 text-center transition-colors",
        selected
          ? "border-accent-tint-border bg-input-hover"
          : "border-line bg-card hover:border-line-strong hover:bg-input",
      )}
    >
      <div className="absolute top-1 left-1">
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
            "size-6",
            entry.favorite
              ? "text-accent hover:text-accent-hover"
              : "opacity-0 group-hover:opacity-100 focus-visible:opacity-100",
          )}
        />
      </div>

      <div className="absolute top-1 right-1">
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
            className="size-6 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
          />
        )}
      </div>

      <div className={classes("pt-1", entry.hidden && "opacity-50")}>
        <EntryIcon
          icon={visual.primary}
          subBadge={visual.subBadge}
          fallbackIcon={providerDefaultIcon(entry.provider)}
          provider={entry.provider}
          size="lg"
          tooltip={entry.description || fullTitle}
        />
      </div>

      <div className={classes("w-full min-w-0", entry.hidden && "opacity-50")}>
        <Tooltip label={fullTitle} onlyWhenTruncated className="flex max-w-full min-w-0 justify-center">
          <p className="line-clamp-2 text-xs font-medium leading-snug text-fg">{entry.name}</p>
        </Tooltip>
        <div className="mt-1 flex items-center justify-center gap-1 text-xs text-fg-muted">
          {StatusIcon && status && run ? (
            <Tooltip
              label={`${strings.entries.lastRun(status.label, formatTimeAgo(run.startedAt, now))}\n${strings.entries.runCount(entry.runCount)}`}
            >
              <StatusIcon size={12} aria-label={status.label} className={classes("shrink-0", status.className)} />
            </Tooltip>
          ) : null}
          <span className="truncate">{providerLabel(entry.provider)}</span>
        </div>
      </div>
    </li>
  )
}
