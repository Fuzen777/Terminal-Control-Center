import { useState } from "react"
import { strings } from "../strings"
import { CAN_START_WITH_WINDOWS, useBackground } from "../useBackground"
import { Button } from "./Button"
import { Card } from "./Card"
import { ShortcutField } from "./ShortcutField"
import { StatusMessage } from "./StatusMessage"

/**
 * The first run's steps once a folder is added: pick a shortcut, then Start with Windows, each skippable. Gone for good
 * once the last is done or skipped; Settings → Background changes either later.
 */
export function SetupSteps() {
  const background = useBackground()
  const [skippedShortcut, setSkippedShortcut] = useState(false)
  const options = background.options
  if (!options || options.setupDone) return null
  // Picking a shortcut moves on by itself.
  const onShortcutStep = options.shortcut === null && !skippedShortcut
  const finish = (startWithWindows: boolean) => void background.save({ setupDone: true, startWithWindows })

  return (
    <Card className="mb-3 flex flex-col gap-3 p-4">
      <div>
        <p className="font-semibold">{onShortcutStep ? strings.setup.shortcutTitle : strings.setup.startupTitle}</p>
        <p className="text-fg-secondary">
          {onShortcutStep
            ? strings.setup.shortcutBody
            : CAN_START_WITH_WINDOWS
              ? strings.setup.startupBody
              : strings.background.startWithWindowsDevelopment}
        </p>
      </div>
      {onShortcutStep ? (
        <div className="flex items-start justify-between gap-3">
          <ShortcutField
            label={strings.setup.shortcutTitle}
            shortcut={options.shortcut}
            onChange={background.setShortcut}
            error={background.error}
          />
          <Button size="sm" variant="ghost" onClick={() => setSkippedShortcut(true)}>
            {strings.setup.skip}
          </Button>
        </div>
      ) : (
        <>
          {background.error && (
            <StatusMessage tone="danger" message={background.error.message} detail={background.error.detail} />
          )}
          <div className="flex justify-end gap-2">
            <Button size="sm" variant="ghost" onClick={() => finish(false)}>
              {strings.setup.skip}
            </Button>
            <Button size="sm" variant="primary" disabled={!CAN_START_WITH_WINDOWS} onClick={() => finish(true)}>
              {strings.setup.startWithWindows}
            </Button>
          </div>
        </>
      )}
    </Card>
  )
}
