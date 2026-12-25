import type { ReactNode } from "react"
import { useQuery } from "@tanstack/react-query"
import { ToastProvider } from "@fuzen/ui/react"
import { notificationOptions, queryKeys } from "../api"
import { prefersReducedMotion } from "../motion"

/** Wraps the app in `@fuzen/ui`'s single toast stack, synced live to Settings → Notifications. */
export function NotificationProvider({ children }: { children: ReactNode }) {
  const { data } = useQuery({
    queryKey: queryKeys.notifications,
    queryFn: notificationOptions,
  })
  return (
    <ToastProvider
      bottomOffset={16}
      showCountdown={data?.showCountdown ?? true}
      sound={data?.sound ?? false}
      keepHistory={data?.keepHistory ?? true}
      reducedMotion={prefersReducedMotion()}
    >
      {children}
    </ToastProvider>
  )
}
