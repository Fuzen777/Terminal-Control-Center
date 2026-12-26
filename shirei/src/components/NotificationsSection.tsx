import { playNotificationChime } from "@fuzen/ui/core"
import type { DesktopNotificationMode } from "../bindings/DesktopNotificationMode"
import type { NotificationCorner } from "../bindings/NotificationCorner"
import { sendTestNotification } from "../api"
import { strings } from "../strings"
import { useNotifications } from "../useNotifications"
import { Button } from "./Button"
import { Card } from "./Card"
import { Checkbox, Field } from "./Field"
import { Section } from "./Section"
import { SegmentedControl } from "./SegmentedControl"
import { StatusMessage } from "./StatusMessage"

const text = strings.notifications

const MODE_OPTIONS = [
  { value: "custom", label: text.modes.custom },
  { value: "native", label: text.modes.native },
  { value: "off", label: text.modes.off },
] as const satisfies readonly { value: DesktopNotificationMode; label: string }[]

const CORNER_OPTIONS = [
  { value: "br", label: text.corners.br },
  { value: "tr", label: text.corners.tr },
  { value: "bl", label: text.corners.bl },
  { value: "tl", label: text.corners.tl },
] as const satisfies readonly { value: NotificationCorner; label: string }[]

/** Settings → Notifications: desktop notification style, corner, cues, history, and event toggles. */
export function NotificationsSection() {
  const { options, error, save } = useNotifications()
  if (!options) return null

  return (
    <Section title={text.title}>
      <Card className="flex flex-col gap-4 p-4">
        <Field label={text.desktopMode} hint={text.desktopModeHint}>
          <div>
            <SegmentedControl
              label={text.desktopMode}
              options={MODE_OPTIONS}
              value={options.desktopMode}
              onChange={(desktopMode) => void save({ desktopMode })}
            />
          </div>
        </Field>

        {options.desktopMode === "custom" && (
          <div className="flex flex-col gap-3 border-t border-line pt-3">
            <Field label={text.corner}>
              <div>
                <SegmentedControl
                  label={text.corner}
                  options={CORNER_OPTIONS}
                  value={options.corner}
                  onChange={(corner) => void save({ corner })}
                />
              </div>
            </Field>
            <Checkbox
              label={text.showCountdown}
              checked={options.showCountdown}
              onChange={(showCountdown) => void save({ showCountdown })}
            />
            <div className="flex flex-wrap items-center gap-3">
              <Checkbox
                label={text.sound}
                checked={options.sound}
                onChange={(sound) => void save({ sound })}
              />
              <Button size="sm" onClick={() => playNotificationChime("info")}>
                {text.testSound}
              </Button>
            </div>
            <div className="flex flex-col gap-1">
              <Checkbox
                label={text.keepHistory}
                checked={options.keepHistory}
                onChange={(keepHistory) => void save({ keepHistory })}
              />
              <p className="text-xs text-fg-muted">{text.keepHistoryHint}</p>
            </div>
          </div>
        )}

        <div className="flex flex-col gap-2 border-t border-line pt-3">
          <span className="font-medium">{text.eventsTitle}</span>
          <Checkbox
            label={text.notifySucceeded}
            checked={options.notifySucceeded}
            onChange={(notifySucceeded) => void save({ notifySucceeded })}
          />
          <Checkbox
            label={text.notifyFailed}
            checked={options.notifyFailed}
            onChange={(notifyFailed) => void save({ notifyFailed })}
          />
        </div>

        <div className="flex items-center justify-end border-t border-line pt-3">
          <Button size="sm" onClick={() => void sendTestNotification()}>
            {text.sendTest}
          </Button>
        </div>

        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </Card>
    </Section>
  )
}
