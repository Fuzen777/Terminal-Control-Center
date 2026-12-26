import { useEffect, useState } from "react"

/** The current time, ticking every `intervalMs` while `ticking`: a running tab's duration, a row's "3 min ago". */
export function useNow(intervalMs: number, ticking = true): number {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    if (!ticking) return
    const timer = window.setInterval(() => setNow(Date.now()), intervalMs)
    return () => window.clearInterval(timer)
  }, [intervalMs, ticking])
  return now
}
