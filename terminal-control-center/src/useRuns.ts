import { useCallback, useEffect, useState } from "react"
import { closeRun, listRuns, onRunChanged, restartRun, runCommandLine, stopRun } from "./api"
import type { RunId } from "./bindings/RunId"
import type { RunInfo } from "./bindings/RunInfo"
import { disposeTerminal, reattachTerminal } from "./terminals"

/** The runs list with `run` in it, in place of its earlier state, or at the end when it's new. */
function withRun(runs: RunInfo[], run: RunInfo): RunInfo[] {
  const index = runs.findIndex(({ id }) => id === run.id)
  if (index === -1) return [...runs, run]
  return runs.map((current, position) => (position === index ? run : current))
}

/** The app's runs as the terminal panel shows them, the tab shown, and what can be done to them. */
export function useRuns() {
  const [runs, setRuns] = useState<RunInfo[]>([])
  const [activeRun, setActiveRun] = useState<RunId | null>(null)

  useEffect(() => {
    let current = true
    // Runs outlive the page (a reload in development): they come back as tabs.
    void listRuns().then((list) => {
      if (!current) return
      setRuns(list)
      setActiveRun((active) => active ?? list.at(-1)?.id ?? null)
    })
    const listening = onRunChanged((run) => setRuns((list) => withRun(list, run)))
    return () => {
      current = false
      void listening.then((unlisten) => unlisten())
    }
  }, [])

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

  const close = useCallback(
    async (run: RunId) => {
      await closeRun(run)
      disposeTerminal(run)
      const index = runs.findIndex(({ id }) => id === run)
      const remaining = runs.filter(({ id }) => id !== run)
      setRuns(remaining)
      // The tab beside it takes its place: the next one, else the one before.
      if (activeRun === run) setActiveRun(remaining[Math.min(index, remaining.length - 1)]?.id ?? null)
    },
    [runs, activeRun],
  )

  return { runs, activeRun, setActiveRun, startCommandLine, stop, rerun, close }
}
