import { useCallback, useEffect, useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import { closeRun, listRuns, onRunChanged, queryKeys, restartRun, runCommandLine, runEntry, stopRun } from "./api"
import type { RunId } from "./bindings/RunId"
import type { RunInfo } from "./bindings/RunInfo"
import type { RunRequest } from "./bindings/RunRequest"
import type { RunStart } from "./bindings/RunStart"
import { disposeTerminal, reattachTerminal } from "./terminals"

/** The runs list with `run` in it, in place of its earlier state, or at the end when it's new. */
function withRun(runs: RunInfo[], run: RunInfo): RunInfo[] {
  const index = runs.findIndex(({ id }) => id === run.id)
  if (index === -1) return [...runs, run]
  return runs.map((current, position) => (position === index ? run : current))
}

/** The app's runs as the terminal panel shows them, the tab shown, and what can be done to them. */
export function useRuns() {
  const queryClient = useQueryClient()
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
    const listening = onRunChanged((run) => {
      setRuns((list) => withRun(list, run))
      // The app records an entry's run before it tells of it: its row, Recent, Most Used and its details read it again.
      if (run.entry !== null) {
        void queryClient.invalidateQueries({ queryKey: queryKeys.entries })
        void queryClient.invalidateQueries({ queryKey: queryKeys.entryDetails })
      }
    })
    return () => {
      current = false
      void listening.then((unlisten) => unlisten())
    }
  }, [queryClient])

  /** Runs an entry, or shows its run in progress: either way its tab becomes the one shown. A Detached entry opens no
   * tab; its row and details read the history again, since no `run-changed` follows. Gives what the run did. */
  const startEntry = useCallback(
    async (request: RunRequest): Promise<RunStart> => {
      const started = await runEntry(request)
      if (started.kind === "detached") {
        void queryClient.invalidateQueries({ queryKey: queryKeys.entries })
        void queryClient.invalidateQueries({ queryKey: queryKeys.entryDetails })
        return started
      }
      const { run } = started
      setRuns((list) => withRun(list, run))
      setActiveRun(run.id)
      return started
    },
    [queryClient],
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

  return { runs, activeRun, setActiveRun, startEntry, startCommandLine, stop, rerun, close }
}
