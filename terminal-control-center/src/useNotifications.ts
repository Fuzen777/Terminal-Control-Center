import { useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { NotificationSettings } from "./bindings/NotificationSettings"
import { notificationOptions, queryKeys, saveNotificationOptions } from "./api"
import { describeUnexpected, type ErrorDescription } from "./errors"
import { strings } from "./strings"

/** Settings → Notifications state and updater. */
export function useNotifications() {
  const queryClient = useQueryClient()
  const options = useQuery({
    queryKey: queryKeys.notifications,
    queryFn: notificationOptions,
  }).data
  const [error, setError] = useState<ErrorDescription | null>(null)

  const save = async (changes: Partial<NotificationSettings>) => {
    if (!options) return
    const next = { ...options, ...changes }
    queryClient.setQueryData(queryKeys.notifications, next)
    try {
      const saved = await saveNotificationOptions(next)
      setError(null)
      queryClient.setQueryData(queryKeys.notifications, saved)
    } catch (failure) {
      queryClient.setQueryData(queryKeys.notifications, options)
      setError({ message: strings.notifications.notSaved, detail: describeUnexpected(failure).detail })
    }
  }

  return { options, error, save }
}
