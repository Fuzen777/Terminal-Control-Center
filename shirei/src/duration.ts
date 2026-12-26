import { strings } from "./strings"

/** A run's length as its tab shows it: "12 s" under a minute, then "3:05", then "1:02:03". */
export function formatDuration(milliseconds: number): string {
  const totalSeconds = Math.max(0, Math.floor(milliseconds / 1000))
  if (totalSeconds < 60) return `${totalSeconds} s`
  const seconds = totalSeconds % 60
  const totalMinutes = Math.floor(totalSeconds / 60)
  const twoDigits = (value: number) => String(value).padStart(2, "0")
  if (totalMinutes < 60) return `${totalMinutes}:${twoDigits(seconds)}`
  return `${Math.floor(totalMinutes / 60)}:${twoDigits(totalMinutes % 60)}:${twoDigits(seconds)}`
}

/** When something happened, from `now`, as the list says it: "Just now", "3 min ago", "2 h ago", "Yesterday",
 * "4 days ago". */
export function formatTimeAgo(at: number, now: number): string {
  const minutes = Math.floor(Math.max(0, now - at) / 60_000)
  if (minutes < 1) return strings.time.justNow
  if (minutes < 60) return strings.time.minutesAgo(minutes)
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return strings.time.hoursAgo(hours)
  return strings.time.daysAgo(Math.floor(hours / 24))
}
