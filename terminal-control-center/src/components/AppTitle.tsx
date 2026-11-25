import { strings } from "../strings"

/** The app's name, top left. */
export function AppTitle() {
  return (
    <div className="flex items-baseline gap-2 px-5 py-4">
      <span className="truncate text-base font-semibold">{strings.appName}</span>
    </div>
  )
}
