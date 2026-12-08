import { useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { BackgroundSettings } from "./bindings/BackgroundSettings"
import type { Shortcut } from "./bindings/Shortcut"
import { backgroundOptions, changeShortcut, queryKeys, saveBackgroundOptions } from "./api"
import { describeShortcutError, describeUnexpected, type ErrorDescription } from "./errors"
import { strings } from "./strings"

/** A development build never registers itself among Windows' startup apps (AGENTS.md → Development and Release Builds). */
export const CAN_START_WITH_WINDOWS = !import.meta.env.DEV

/** Settings → Background, as the settings and the first run's steps show it, and the ways to change it. A change that
 * fails leaves the settings as they were and says why in `error`. */
export function useBackground() {
  const queryClient = useQueryClient()
  const options = useQuery({ queryKey: queryKeys.background, queryFn: backgroundOptions }).data
  const [error, setError] = useState<ErrorDescription | null>(null)

  const saved = (settings: BackgroundSettings) => {
    setError(null)
    queryClient.setQueryData(queryKeys.background, settings)
  }

  const setShortcut = async (shortcut: Shortcut | null): Promise<boolean> => {
    try {
      saved(await changeShortcut(shortcut))
      return true
    } catch (failure) {
      setError(describeShortcutError(failure))
      return false
    }
  }

  const save = async (changes: Partial<Pick<BackgroundSettings, "startWithWindows" | "setupDone">>) => {
    if (!options) return
    try {
      saved(await saveBackgroundOptions({ ...options, ...changes }))
    } catch (failure) {
      setError({ message: strings.background.notSaved, detail: describeUnexpected(failure).detail })
    }
  }

  return { options, error, clearError: () => setError(null), setShortcut, save }
}
