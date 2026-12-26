import { useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { RunsSettings } from "./bindings/RunsSettings"
import { queryKeys, runsOptions, saveRunsOptions } from "./api"
import { describeUnexpected, type ErrorDescription } from "./errors"
import { strings } from "./strings"

/**
 * Settings → Runs and the way to change it. Defaults to `ask` while loading.
 */
export function useRunsSettings() {
  const queryClient = useQueryClient()
  const options = useQuery({ queryKey: queryKeys.runs, queryFn: runsOptions }).data
  const [error, setError] = useState<ErrorDescription | null>(null)

  const save = async (changes: Partial<RunsSettings>) => {
    const base = options ?? { alreadyRunning: "ask" }
    const changed: RunsSettings = { ...base, ...changes }
    try {
      const saved = await saveRunsOptions(changed)
      setError(null)
      queryClient.setQueryData(queryKeys.runs, saved)
    } catch (failure) {
      setError({ message: strings.runsSettings.notSaved, detail: describeUnexpected(failure).detail })
    }
  }

  return { options, error, save }
}
