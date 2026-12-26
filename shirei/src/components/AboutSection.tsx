import { useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import { WhatsNewAboutRow } from "@fuzen/ui/react"
import appIconSvg from "../../src-tauri/icons/source.svg?raw"
import type { AppInfo } from "../bindings/AppInfo"
import { openDataFolder, queryKeys } from "../api"
import { describeUnexpected, type ErrorDescription } from "../errors"
import { strings } from "../strings"
import { useWhatsNew } from "../useWhatsNew"
import { Button } from "./Button"
import { Card } from "./Card"
import { Section } from "./Section"
import { StatusMessage } from "./StatusMessage"

const text = strings.about

/** Settings → About: What's New row, version, and data folder with Open Data Folder. */
export function AboutSection({ onOpenWhatsNew }: { onOpenWhatsNew: () => void }) {
  // Read once before the first render (main.tsx).
  const appInfo = useQueryClient().getQueryData<AppInfo>(queryKeys.appInfo)
  const whatsNew = useWhatsNew(appInfo?.version)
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
      <WhatsNewAboutRow
        appName={strings.appName}
        appIcon={appIconSvg}
        version={appInfo?.version ?? ""}
        hasUnseen={whatsNew.hasUnseen}
        autoOpen={whatsNew.options?.autoOpen ?? true}
        onOpenWhatsNew={onOpenWhatsNew}
        onToggleAutoOpen={(autoOpen) => void whatsNew.setAutoOpen(autoOpen)}
      />
      <Card className="flex flex-col gap-4 p-4">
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
