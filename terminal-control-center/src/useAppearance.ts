import { useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { AppearanceSettings } from "./bindings/AppearanceSettings"
import { appearanceOptions, queryKeys, saveAppearanceOptions } from "./api"
import { describeUnexpected, type ErrorDescription } from "./errors"
import { strings } from "./strings"
import { applyAppearance } from "./theme"

/**
 * Settings → Appearance and the way to change it. A change shows at once and is then saved; one that fails to save
 * goes back to what was saved and says why in `error`.
 */
export function useAppearance() {
  const queryClient = useQueryClient()
  const options = useQuery({ queryKey: queryKeys.appearance, queryFn: appearanceOptions }).data
  const [error, setError] = useState<ErrorDescription | null>(null)

  const save = async (changes: Partial<AppearanceSettings>) => {
    if (!options) return
    const changed = { ...options, ...changes }
    applyAppearance(changed)
    try {
      const saved = await saveAppearanceOptions(changed)
      setError(null)
      queryClient.setQueryData(queryKeys.appearance, saved)
      applyAppearance(saved)
    } catch (failure) {
      applyAppearance(options)
      setError({ message: strings.appearance.notSaved, detail: describeUnexpected(failure).detail })
    }
  }

  return { options, error, save }
}
