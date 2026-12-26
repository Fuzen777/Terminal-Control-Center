import { useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { ProviderId } from "../bindings/ProviderId"
import { listSources, queryKeys, setSource } from "../api"
import { providerIcons, providerLabel } from "../providers"
import { strings } from "../strings"
import { useEntries } from "../useLibrary"
import { Card } from "./Card"
import { Checkbox } from "./Field"
import { Section } from "./Section"
import { StatusMessage } from "./StatusMessage"

/** Settings → Sources: each script type on or off, saved the moment it changes, with how many entries it has. */
export function SourcesSettings() {
  const queryClient = useQueryClient()
  const sources = useQuery({ queryKey: queryKeys.sources, queryFn: listSources }).data ?? []
  const entries = useEntries().data?.entries ?? []
  const [failed, setFailed] = useState(false)

  const counts = new Map<ProviderId, number>()
  for (const entry of entries) counts.set(entry.provider, (counts.get(entry.provider) ?? 0) + 1)

  const change = async (provider: ProviderId, enabled: boolean) => {
    setFailed(false)
    try {
      queryClient.setQueryData(queryKeys.sources, await setSource(provider, enabled))
    } catch {
      setFailed(true)
    }
  }

  return (
    <Section title={strings.sources.title}>
      <p className="text-xs text-fg-muted">{strings.sources.hint}</p>
      {failed && <StatusMessage tone="danger" message={strings.sources.notSaved} />}
      <Card className="flex flex-col divide-y divide-line">
        {sources.map(({ provider, enabled }) => {
          const Icon = providerIcons[provider]
          return (
            <div key={provider} className="flex items-center gap-3 px-3 py-2">
              <Icon aria-hidden className="size-4 shrink-0 text-fg-muted" />
              <div className="flex-1">
                <Checkbox
                  label={providerLabel(provider)}
                  checked={enabled}
                  onChange={(on) => void change(provider, on)}
                />
              </div>
              <span className="text-xs text-fg-muted tabular-nums">
                {enabled ? strings.sources.entryCount(counts.get(provider) ?? 0) : strings.sources.off}
              </span>
            </div>
          )
        })}
      </Card>
    </Section>
  )
}
