import { useCallback, useEffect, useRef, useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import {
  closeRun,
  listRuns,
  onElevatedRunEnded,
  onRegistryChanged,
  onRunChanged,
  onRunClosed,
  queryKeys,
  restartRun,
  runCommandLine,
  runEntry,
  stopRun,
  undoRegistry,
} from "./api"
import type { EntryKey } from "./bindings/EntryKey"
import type { RunId } from "./bindings/RunId"
import type { RunInfo } from "./bindings/RunInfo"
import type { RunRequest } from "./bindings/RunRequest"
import type { RunStart } from "./bindings/RunStart"
import { disposeTerminal, reattachTerminal } from "./terminals"

/** The runs list with `run` in it, in place of its earlier state, or at the end when it's new. */
export function withRun(runs: RunInfo[], run: RunInfo): RunInfo[] {
  const index = runs.findIndex(({ id }) => id === run.id)
  if (index === -1) return [...runs, run]
  return runs.map((current, position) => (position === index ? run : current))
}

/** The active tab after closing `closed`: keeps the current one if another tab closed, else picks the neighbor. */
export function nextActiveRunAfterClose(
  runs: readonly RunInfo[],
  activeRun: RunId | null,
  closed: RunId,
): RunId | null {
  if (activeRun !== closed) return activeRun
  const index = runs.findIndex(({ id }) => id === closed)
  const remaining = runs.filter(({ id }) => id !== closed)
  if (remaining.length === 0) return null
  return remaining[Math.min(Math.max(index, 0), remaining.length - 1)]?.id ?? null
}

/** The app's runs as the terminal panel shows them, the tab shown, and what can be done to them. */
export function useRuns() {
  const queryClient = useQueryClient()
  const [runs, setRuns] = useState<RunInfo[]>([])
  const [activeRun, setActiveRun] = useState<RunId | null>(null)
  const closedIds = useRef(new Set<RunId>())
  const runsRef = useRef(runs)
  useEffect(() => {
    runsRef.current = runs
  }, [runs])

  useEffect(() => {
    let current = true
    // Runs outlive the page (a reload in development): they come back as tabs.
    void listRuns().then((list) => {
      if (!current) return
      setRuns(list)
      setActiveRun((active) => active ?? list.at(-1)?.id ?? null)
    })
    const refreshEntries = () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.entries })
      void queryClient.invalidateQueries({ queryKey: queryKeys.entryDetails })
    }
    const listening = onRunChanged((run) => {
      if (!closedIds.current.has(run.id)) setRuns((list) => withRun(list, run))
      // The app records an entry's run before it tells of it: its row, Recent, Most Used and its details read it again.
      if (run.entry !== null) refreshEntries()
    })
    const listeningToClosed = onRunClosed((run) => {
      closedIds.current.add(run.id)
      setRuns((list) => list.filter(({ id }) => id !== run.id))
      if (run.entry !== null) refreshEntries()
    })
    // A registry file's status and Undo Last Apply change once its import or undo ended; a run in an administrator's
    // window ends with no `run-changed`.
    const listeningToRegistry = onRegistryChanged(refreshEntries)
    const listeningToWindows = onElevatedRunEnded(refreshEntries)
    return () => {
      current = false
      for (const unlistening of [listening, listeningToClosed, listeningToRegistry, listeningToWindows]) {
        void unlistening.then((unlisten) => unlisten())
      }
    }
  }, [queryClient])

  /** Shows what a start did: a tab becomes the one shown. With no tab (Detached, an administrator's window, a declined
   * prompt), the rows and details read the history again, since no `run-changed` follows. */
  const show = useCallback(
    (started: RunStart): RunStart => {
      if (started.kind !== "tab") {
        void queryClient.invalidateQueries({ queryKey: queryKeys.entries })
        void queryClient.invalidateQueries({ queryKey: queryKeys.entryDetails })
        return started
      }
      const { run, reused } = started
      setRuns((list) => withRun(list, run))
      setActiveRun(run.id)
      if (reused) reattachTerminal(run.id)
      return started
    },
    [queryClient],
  )

  /** Runs an entry, or shows its run in progress. Gives what the run did. */
  const startEntry = useCallback(async (request: RunRequest) => show(await runEntry(request)), [show])

  /** Undoes a registry file's latest import, in a tab named `title`. */
  const startUndo = useCallback(
    async (entry: EntryKey, title: string) => show(await undoRegistry(entry, title)),
    [show],
  )

  const startCommandLine = useCallback(async (text: string) => {
    const run = await runCommandLine(text)
    setRuns((list) => withRun(list, run))
    setActiveRun(run.id)
  }, [])

  const stop = useCallback((run: RunId) => void stopRun(run), [])

  const rerun = useCallback(async (run: RunId) => {
    const restarted = await restartRun(run)
    setRuns((list) => withRun(list, restarted))
    reattachTerminal(run)
  }, [])

  const close = useCallback(async (run: RunId) => {
    closedIds.current.add(run)
    await closeRun(run)
    disposeTerminal(run)
    const snapshot = runsRef.current
    setRuns((list) => list.filter(({ id }) => id !== run))
    setActiveRun((active) => nextActiveRunAfterClose(snapshot, active, run))
  }, [])

  return { runs, activeRun, setActiveRun, startEntry, startUndo, startCommandLine, stop, rerun, close }
}
