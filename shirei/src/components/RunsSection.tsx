import type { AlreadyRunningAction } from "../bindings/AlreadyRunningAction"
import { strings } from "../strings"
import { useRunsSettings } from "../useRunsSettings"
import { Card } from "./Card"
import { Field } from "./Field"
import { Section } from "./Section"
import { SegmentedControl } from "./SegmentedControl"
import { StatusMessage } from "./StatusMessage"

const text = strings.runsSettings

const ACTION_OPTIONS = [
  { value: "ask", label: text.actions.ask },
  { value: "focusExisting", label: text.actions.focusExisting },
  { value: "stopAndRestart", label: text.actions.stopAndRestart },
  { value: "runInNewTab", label: text.actions.runInNewTab },
] as const satisfies readonly { value: AlreadyRunningAction; label: string }[]

/** Settings → Runs: default action when running an entry that already has an active terminal tab. */
export function RunsSection() {
  const { options, save, error } = useRunsSettings()

  return (
    <Section title={text.title}>
      <Card className="flex flex-col gap-4 p-4">
        <Field label={text.alreadyRunning} hint={text.alreadyRunningHint}>
          <div>
            <SegmentedControl
              label={text.alreadyRunning}
              options={ACTION_OPTIONS}
              value={options?.alreadyRunning ?? "ask"}
              disabled={!options}
              onChange={(alreadyRunning) => void save({ alreadyRunning })}
            />
          </div>
        </Field>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </Card>
    </Section>
  )
}
