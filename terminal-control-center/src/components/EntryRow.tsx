import type { Entry } from "../bindings/Entry"
import { providerIcons, providerLabel } from "../providers"
import { entryPlace } from "../search"
import { strings } from "../strings"

interface EntryRowProps {
  entry: Entry
}

/** An entry in the list: its type's icon, where it sits then its name, and its summary, each cut short to one line.
 * The full name and the full description are their hover texts. */
export function EntryRow({ entry }: EntryRowProps) {
  const Icon = providerIcons[entry.provider]
  const place = entryPlace(entry)
  const prefix = place.length > 0 ? place.join(strings.places.separator) + strings.places.separator : ""
  return (
    <li className="flex items-center gap-3 rounded-md px-3 py-1.5">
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
    </li>
  )
}
