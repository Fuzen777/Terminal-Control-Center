import type { RegistryStatus } from "../bindings/RegistryStatus"
import { strings } from "../strings"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

/** Each status's colors: Applied is a success, Partly a warning; the others are neutral. */
const TONES: Record<RegistryStatus, string> = {
  applied: "border-success/30 bg-success/15 text-success",
  partly: "border-warning/30 bg-warning/15 text-warning",
  notApplied: "border-line bg-input text-fg-secondary",
  nothingToApply: "border-line text-fg-muted",
}

/** A registry file's status, as a badge on its row and in its details; its hover text says what it means. */
export function RegistryStatusBadge({ status, className }: { status: RegistryStatus; className?: string }) {
  return (
    <Tooltip label={strings.registry.statusHints[status]}>
      <span
        className={classes(
          "shrink-0 rounded border px-1.5 py-px text-[11px] leading-4 font-medium whitespace-nowrap",
          TONES[status],
          className,
        )}
      >
        {strings.registry.statuses[status]}
      </span>
    </Tooltip>
  )
}
