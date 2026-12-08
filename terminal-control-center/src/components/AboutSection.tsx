import { useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import type { AppInfo } from "../bindings/AppInfo"
import { openDataFolder, queryKeys } from "../api"
import { describeUnexpected, type ErrorDescription } from "../errors"
import { strings } from "../strings"
import { Button } from "./Button"
import { Card } from "./Card"
import { Section } from "./Section"
import { StatusMessage } from "./StatusMessage"

const text = strings.about

/** Settings → About: the app's version, and where it keeps its data, with a button that shows the folder. */
export function AboutSection() {
  // Read once before the first render (main.tsx).
  const appInfo = useQueryClient().getQueryData<AppInfo>(queryKeys.appInfo)
  const [opening, setOpening] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)

  const open = async () => {
    setOpening(true)
    setError(null)
    try {
      await openDataFolder()
    } catch (failure) {
      setError({ ...describeUnexpected(failure), message: text.notOpened })
    } finally {
      setOpening(false)
    }
  }

  return (
    <Section title={text.title}>
      <Card className="flex flex-col gap-4 p-4">
        <div className="flex flex-col gap-1.5">
          <span className="font-medium">{text.version}</span>
          <span className="text-fg-secondary tabular-nums select-text">{appInfo?.version}</span>
        </div>
        <div className="flex flex-col gap-1.5">
          <span className="font-medium">{text.dataFolder}</span>
          <div className="flex items-center gap-3">
            <span className="min-w-0 flex-1 font-mono text-xs break-all text-fg-muted select-text">
              {appInfo?.dataFolder}
            </span>
            <Button size="sm" loading={opening} disabled={!appInfo?.dataFolder} onClick={() => void open()}>
              {text.openDataFolder}
            </Button>
          </div>
          <p className="text-xs text-fg-muted">{text.dataFolderHint}</p>
        </div>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </Card>
    </Section>
  )
}
