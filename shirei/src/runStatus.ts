import {
  CircleArrowOutUpRight,
  CircleCheck,
  CircleSlash,
  CircleStop,
  CircleX,
  Loader2,
  type LucideIcon,
} from "lucide-react"
import type { RunOutcome } from "./bindings/RunOutcome"
import type { RunState } from "./bindings/RunState"
import { strings } from "./strings"

/** How a run is shown: an icon (never color alone), what it says, and the icon's color. */
export interface RunStatus {
  icon: LucideIcon
  label: string
  className: string
}

/** A run's state, in progress or as it ended, for its tab, its row and the details. */
export function runStatus(state: RunState | RunOutcome, exitCode: number | null): RunStatus {
  switch (state) {
    case "running":
      return { icon: Loader2, label: strings.runs.running, className: "animate-spin text-fg-muted" }
    case "succeeded":
      return { icon: CircleCheck, label: strings.runs.succeeded, className: "text-success" }
    case "failed":
      return { icon: CircleX, label: strings.runs.failed(exitCode), className: "text-danger" }
    case "stopped":
      return { icon: CircleStop, label: strings.runs.stopped, className: "text-fg-muted" }
    case "detached":
      return { icon: CircleArrowOutUpRight, label: strings.runs.started, className: "text-fg-muted" }
    case "cancelled":
      return { icon: CircleSlash, label: strings.runs.cancelled, className: "text-fg-muted" }
  }
}
