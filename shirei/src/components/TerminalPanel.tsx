import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from "react"
import {
  ArrowDown,
  ArrowUp,
  ChevronDown,
  ChevronUp,
  Maximize2,
  Minimize2,
  RotateCw,
  Search,
  Square,
  X,
} from "lucide-react"
import type { RunId } from "../bindings/RunId"
import type { RunInfo } from "../bindings/RunInfo"
import { formatDuration } from "../duration"
import { MINIMUM_HEIGHT, ROOM_KEPT_ABOVE, type PanelLayout } from "../panelLayout"
import { runStatus } from "../runStatus"
import { inTerminal, SHORTCUT_KEYS, windowShortcut } from "../shortcuts"
import { useNow } from "../useNow"
import { strings } from "../strings"
import { endTerminalFind, findInTerminal, fitTerminal, focusTerminal, showTerminal } from "../terminals"
import { Button } from "./Button"
import { TextInput } from "./Field"
import { IconButton } from "./IconButton"
import { Modal } from "./Modal"
import { Tooltip } from "./Tooltip"
import { classes } from "./styles"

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

function closesWithoutConfirmation(run: RunInfo): boolean {
  return run.state !== "running" || run.ongoing
}

/**
 * The runs' terminals along the bottom of the content layer: a tab per run, the shown run's actions, and the
 * terminal itself. Dragging its top edge resizes it; it collapses to its tabs or fills the content layer. In a
 * terminal, Ctrl+Shift+F finds in its output and Ctrl+Shift+W closes a finished or ongoing run.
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
  const now = useNow(
    1000,
    runs.some(({ state }) => state === "running"),
  )
  const shown = runs.find(({ id }) => id === activeRun)
  const open = !layout.collapsed
  const [finding, setFinding] = useState(false)
  const [closingRunId, setClosingRunId] = useState<RunId | null>(null)
  const closingRun = closingRunId === null ? null : (runs.find(({ id }) => id === closingRunId) ?? null)
  const showFind = finding && open && shown !== undefined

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

  // The terminal's own shortcuts, from its keys that xterm.js leaves to the app (`belongsToApp`).
  const onTerminalKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (!inTerminal(event.target)) return
    const shortcut = windowShortcut(event.nativeEvent, true)
    if (shortcut === "findInTerminal") setFinding(true)
    else if (shortcut === "closeRun" && shown && closesWithoutConfirmation(shown)) onClose(shown.id)
    else return
    event.preventDefault()
    event.stopPropagation()
  }

  const endFind = () => {
    setFinding(false)
    if (shown) {
      endTerminalFind(shown.id)
      focusTerminal(shown.id)
    }
  }

  return (
    <section
      ref={panel}
      aria-label={strings.runs.panel}
      onKeyDown={onTerminalKeyDown}
      // Open at its height, it gives way down to its least when the details below need the room.
      style={layout.maximized || layout.collapsed ? undefined : { height: layout.height, minHeight: MINIMUM_HEIGHT }}
      className={classes(
        "relative flex flex-col border-t border-line",
        layout.maximized ? "min-h-0 flex-1" : layout.collapsed ? "shrink-0" : "shrink",
      )}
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
            <RunTab
              key={run.id}
              run={run}
              now={now}
              selected={run.id === activeRun}
              onSelect={onSelect}
              onMiddleClick={(target) => {
                if (closesWithoutConfirmation(target)) onClose(target.id)
                else setClosingRunId(target.id)
              }}
            />
          ))}
        </div>
        {showFind ? (
          <TerminalFind run={shown.id} onEnd={endFind} />
        ) : (
          shown &&
          open && (
            <IconButton
              label={strings.runs.find}
              keys={SHORTCUT_KEYS.findInTerminal}
              icon={Search}
              onClick={() => setFinding(true)}
            />
          )
        )}
        {shown?.state === "running" && (
          <IconButton
            label={strings.runs.stop}
            icon={Square}
            filled
            className="text-danger! hover:text-danger!"
            onClick={() => onStop(shown.id)}
          />
        )}
        {shown && shown.state !== "running" && (
          <IconButton label={strings.runs.rerun} icon={RotateCw} onClick={() => onRerun(shown.id)} />
        )}
        {shown && closesWithoutConfirmation(shown) && (
          <IconButton label={strings.runs.close} keys={SHORTCUT_KEYS.closeRun} icon={X} onClick={() => onClose(shown.id)} />
        )}
        <IconButton
          label={layout.collapsed ? strings.runs.expand : strings.runs.collapse}
          keys={SHORTCUT_KEYS.togglePanel}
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
      {closingRun && (
        <Modal
          title={strings.runs.closeRunning.title}
          onClose={() => setClosingRunId(null)}
          actions={
            <>
              <Button variant="ghost" onClick={() => setClosingRunId(null)}>
                {strings.runs.closeRunning.cancel}
              </Button>
              <Button
                variant="danger"
                onClick={() => {
                  const id = closingRun.id
                  setClosingRunId(null)
                  onClose(id)
                }}
              >
                {strings.runs.closeRunning.confirm}
              </Button>
            </>
          }
        >
          <p className="text-sm text-fg-secondary">{strings.runs.closeRunning.body(closingRun.title)}</p>
        </Modal>
      )}
    </section>
  )
}

interface RunTabProps {
  run: RunInfo
  now: number
  selected: boolean
  onSelect: (run: RunId) => void
  onMiddleClick: (run: RunInfo) => void
}

/** A run's tab: how it is (an icon, never color alone), its title and how long it ran. */
function RunTab({ run, now, selected, onSelect, onMiddleClick }: RunTabProps) {
  const state = runStatus(run.state, run.exitCode)
  const StateIcon = state.icon
  const duration = (run.endedAt ?? now) - run.startedAt
  const tooltip =
    run.state === "running" && run.ongoing
      ? `${run.title}\n${state.label}\n${strings.runs.ongoingHint}`
      : `${run.title}\n${state.label}`
  return (
    <Tooltip label={tooltip}>
      <button
        type="button"
        role="tab"
        aria-selected={selected}
        onClick={() => onSelect(run.id)}
        // Prevent Windows' middle-click autoscroll from taking the press.
        onMouseDown={(event) => {
          if (event.button === 1) event.preventDefault()
        }}
        onAuxClick={(event) => {
          if (event.button !== 1) return
          event.preventDefault()
          onMiddleClick(run)
        }}
        className={classes(
          "flex h-8 max-w-64 shrink-0 items-center gap-2 rounded-md px-2.5 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-accent",
          selected ? "bg-input text-fg" : "text-fg-secondary hover:bg-input hover:text-fg",
        )}
      >
        <StateIcon size={14} aria-label={state.label} className={classes("shrink-0", state.className)} />
        {/* A command line typed in development is code; an entry's tab has its name line. */}
        <span className={classes("truncate text-xs", run.entry === null && "font-mono")}>{run.title}</span>
        <span className="shrink-0 text-xs text-fg-muted tabular-nums">{formatDuration(duration)}</span>
      </button>
    </Tooltip>
  )
}

interface TerminalFindProps {
  run: RunId
  /** Escape or Close: the terminal takes the keyboard back. */
  onEnd: () => void
}

/** Find in the shown run's output: Enter selects the next match, Shift+Enter the one before, going round. */
function TerminalFind({ run, onEnd }: TerminalFindProps) {
  const [text, setText] = useState("")
  const [noMatch, setNoMatch] = useState(false)

  const find = (forward: boolean, searched = text, incremental = false) => {
    setNoMatch(searched !== "" && !findInTerminal(run, searched, forward, incremental))
  }

  return (
    <div className="mr-1 flex items-center gap-1 border-r border-line pr-1">
      {noMatch && <span className="px-1 text-xs text-fg-muted">{strings.runs.noMatches}</span>}
      <TextInput
        autoFocus
        aria-label={strings.runs.find}
        aria-invalid={noMatch}
        placeholder={strings.runs.findPlaceholder}
        value={text}
        onChange={(event) => {
          setText(event.target.value)
          find(true, event.target.value, true)
        }}
        onKeyDown={(event) => {
          if (event.key === "Enter") find(!event.shiftKey)
          else if (event.key === "Escape") onEnd()
          else return
          // Escape goes no further: it would hide the window.
          event.preventDefault()
          event.stopPropagation()
        }}
        className="h-7 w-48 text-xs"
      />
      <IconButton
        label={strings.runs.previousMatch}
        icon={ArrowUp}
        disabled={text === ""}
        onClick={() => find(false)}
      />
      <IconButton label={strings.runs.nextMatch} icon={ArrowDown} disabled={text === ""} onClick={() => find(true)} />
      <IconButton label={strings.runs.closeFind} icon={X} onClick={onEnd} />
    </div>
  )
}
