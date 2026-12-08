import { strings } from "../strings"
import { CAN_START_WITH_WINDOWS, useBackground } from "../useBackground"
import { Card } from "./Card"
import { Checkbox } from "./Field"
import { Section } from "./Section"
import { ShortcutField } from "./ShortcutField"

/** Settings → Background: the shortcut and Start with Windows, each saved the moment it changes. */
export function BackgroundSection() {
  const background = useBackground()
  const options = background.options
  if (!options) return null
  return (
    <Section title={strings.background.title}>
      <Card className="flex flex-col gap-4 p-4">
        <div className="flex flex-col gap-1.5">
          <span className="font-medium">{strings.background.shortcut}</span>
          <ShortcutField
            label={strings.background.shortcut}
            shortcut={options.shortcut}
            onChange={background.setShortcut}
            error={background.error}
          />
          <p className="text-xs text-fg-muted">{strings.background.shortcutHint}</p>
        </div>
        <div className="flex flex-col gap-1.5">
          <Checkbox
            label={strings.background.startWithWindows}
            checked={options.startWithWindows}
            disabled={!CAN_START_WITH_WINDOWS}
            onChange={(startWithWindows) => void background.save({ startWithWindows })}
          />
          <p className="text-xs text-fg-muted">
            {CAN_START_WITH_WINDOWS ? strings.background.startWithWindowsHint : strings.background.startWithWindowsDevelopment}
          </p>
        </div>
      </Card>
    </Section>
  )
}
