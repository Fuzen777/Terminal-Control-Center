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
