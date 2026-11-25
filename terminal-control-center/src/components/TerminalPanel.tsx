import { useEffect, useRef, useState, type PointerEvent } from "react"
import {
  ChevronDown,
  ChevronUp,
  CircleCheck,
  CircleStop,
  CircleX,
  Loader2,
  Maximize2,
  Minimize2,
  RotateCw,
  Square,
  X,
} from "lucide-react"
import type { RunId } from "../bindings/RunId"
import type { RunInfo } from "../bindings/RunInfo"
import { formatDuration } from "../duration"
import { MINIMUM_HEIGHT, ROOM_KEPT_ABOVE, type PanelLayout } from "../panelLayout"
import { strings } from "../strings"
import { fitTerminal, showTerminal } from "../terminals"
import { IconButton } from "./IconButton"
import { classes } from "./styles"

/** The current time, ticking every second while `ticking`. */
function useNow(ticking: boolean): number {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    if (!ticking) return
    const timer = window.setInterval(() => setNow(Date.now()), 1000)
    return () => window.clearInterval(timer)
  }, [ticking])
  return now
}

interface TerminalPanelProps {
  runs: RunInfo[]
  activeRun: RunId | null
  onSelect: (run: RunId) => void
  onStop: (run: RunId) => void
  onRerun: (run: RunId) => void
  onClose: (run: RunId) => void
  layout: PanelLayout
  onLayoutChange: (layout: PanelLayout) => void
}

/**
 * The runs' terminals along the bottom of the content layer: a tab per run, the shown run's actions, and the
 * terminal itself. Dragging its top edge resizes it; it collapses to its tabs or fills the content layer.
 */
export function TerminalPanel({
  runs,
  activeRun,
  onSelect,
  onStop,
  onRerun,
  onClose,
  layout,
  onLayoutChange,
}: TerminalPanelProps) {
  const host = useRef<HTMLDivElement>(null)
  const panel = useRef<HTMLElement>(null)
  const now = useNow(runs.some(({ state }) => state === "running"))
  const shown = runs.find(({ id }) => id === activeRun)
  const open = !layout.collapsed

  useEffect(() => {
    if (activeRun === null || !open || !host.current) return
    showTerminal(activeRun, host.current)
  }, [activeRun, open])

  useEffect(() => {
    const container = host.current
    if (activeRun === null || !open || !container) return
    const observer = new ResizeObserver(() => fitTerminal(activeRun))
    observer.observe(container)
    return () => observer.disconnect()
  }, [activeRun, open])

  const startResizing = (event: PointerEvent<HTMLDivElement>) => {
    const element = panel.current
    const content = element?.parentElement
    if (!element || !content || layout.collapsed || layout.maximized) return
    const handle = event.currentTarget
    handle.setPointerCapture(event.pointerId)
    const startY = event.clientY
    const startHeight = element.offsetHeight
    const tallest = Math.max(MINIMUM_HEIGHT, content.clientHeight - ROOM_KEPT_ABOVE)
    const move = (moved: globalThis.PointerEvent) => {
      const height = Math.min(tallest, Math.max(MINIMUM_HEIGHT, startHeight + startY - moved.clientY))
      onLayoutChange({ ...layout, height })
    }
    const end = () => {
      handle.removeEventListener("pointermove", move)
      handle.removeEventListener("pointerup", end)
      handle.removeEventListener("pointercancel", end)
    }
    handle.addEventListener("pointermove", move)
    handle.addEventListener("pointerup", end)
    handle.addEventListener("pointercancel", end)
  }

  return (
    <section
      ref={panel}
      aria-label={strings.runs.panel}
      style={layout.maximized || layout.collapsed ? undefined : { height: layout.height }}
      className={classes("relative flex shrink-0 flex-col border-t border-line", layout.maximized && "min-h-0 flex-1")}
    >
      {open && !layout.maximized && (
        <div
          role="separator"
          aria-orientation="horizontal"
          aria-label={strings.runs.resize}
          onPointerDown={startResizing}
          className="absolute inset-x-0 -top-1 z-10 h-2 cursor-row-resize"
        />
      )}
      <div className="flex h-10 shrink-0 items-center gap-1 px-2">
        <div role="tablist" className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
          {runs.map((run) => (
            <RunTab key={run.id} run={run} now={now} selected={run.id === activeRun} onSelect={onSelect} />
          ))}
        </div>
        {shown?.state === "running" && <IconButton label={strings.runs.stop} icon={Square} onClick={() => onStop(shown.id)} />}
        {shown && shown.state !== "running" && (
          <>
            <IconButton label={strings.runs.rerun} icon={RotateCw} onClick={() => onRerun(shown.id)} />
            <IconButton label={strings.runs.close} icon={X} onClick={() => onClose(shown.id)} />
          </>
        )}
        <IconButton
          label={layout.collapsed ? strings.runs.expand : strings.runs.collapse}
          icon={layout.collapsed ? ChevronUp : ChevronDown}
          onClick={() => onLayoutChange({ ...layout, collapsed: !layout.collapsed, maximized: false })}
        />
        <IconButton
          label={layout.maximized ? strings.runs.restore : strings.runs.maximize}
          icon={layout.maximized ? Minimize2 : Maximize2}
          aria-pressed={layout.maximized}
          onClick={() => onLayoutChange({ ...layout, maximized: !layout.maximized, collapsed: false })}
        />
      </div>
      <div ref={host} hidden={!open} className="min-h-0 flex-1 pb-2 pl-3" />
    </section>
  )
}

interface RunTabProps {
  run: RunInfo
  now: number
  selected: boolean
  onSelect: (run: RunId) => void
}

/** A run's tab: how it is (an icon, never color alone), its title and how long it ran. */
function RunTab({ run, now, selected, onSelect }: RunTabProps) {
  const state = describeState(run)
  const StateIcon = state.icon
  const duration = (run.endedAt ?? now) - run.startedAt
  return (
    <button
      type="button"
      role="tab"
      aria-selected={selected}
      title={`${run.title}\n${state.label}`}
      onClick={() => onSelect(run.id)}
      className={classes(
        "flex h-8 max-w-64 shrink-0 items-center gap-2 rounded-md px-2.5 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-accent",
        selected ? "bg-input text-fg" : "text-fg-secondary hover:bg-input hover:text-fg",
      )}
    >
      <StateIcon size={14} aria-label={state.label} className={classes("shrink-0", state.className)} />
      <span className="truncate font-mono text-xs">{run.title}</span>
      <span className="shrink-0 text-xs text-fg-muted tabular-nums">{formatDuration(duration)}</span>
    </button>
  )
}

function describeState(run: RunInfo) {
  switch (run.state) {
    case "running":
      return { icon: Loader2, label: strings.runs.running, className: "animate-spin text-fg-muted" }
    case "succeeded":
      return { icon: CircleCheck, label: strings.runs.succeeded, className: "text-success" }
    case "failed":
      return { icon: CircleX, label: strings.runs.failed(run.exitCode), className: "text-danger" }
    case "stopped":
      return { icon: CircleStop, label: strings.runs.stopped, className: "text-fg-muted" }
  }
}
