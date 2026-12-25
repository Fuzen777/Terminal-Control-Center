import { useMemo } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import { parseChangelog, releasesBetween } from "@fuzen/ui/core"
import changelogMarkdown from "../../CHANGELOG.md?raw"
import { queryKeys, saveWhatsNewOptions, whatsNewOptions } from "./api"
import type { WhatsNewSettings } from "./bindings/WhatsNewSettings"

const ALL_RELEASES = parseChangelog(changelogMarkdown)

export function getAllReleases() {
  return ALL_RELEASES
}

/** Settings → About: What's New state and helpers. */
export function useWhatsNew(currentVersion: string | undefined) {
  const queryClient = useQueryClient()
  const options = useQuery({
    queryKey: queryKeys.whatsNew,
    queryFn: whatsNewOptions,
  }).data

  const seenVersion = options?.seenVersion ?? null
  const unseenReleases = useMemo(() => {
    if (!currentVersion || !seenVersion) return []
    return releasesBetween(ALL_RELEASES, seenVersion, currentVersion)
  }, [currentVersion, seenVersion])

  const save = async (changes: Partial<WhatsNewSettings>) => {
    if (!options) return
    const next = { ...options, ...changes }
    queryClient.setQueryData(queryKeys.whatsNew, next)
    try {
      const saved = await saveWhatsNewOptions(next)
      queryClient.setQueryData(queryKeys.whatsNew, saved)
    } catch {
      queryClient.setQueryData(queryKeys.whatsNew, options)
    }
  }

  return {
    options,
    releases: ALL_RELEASES,
    unseenReleases,
    hasUnseen: Boolean(currentVersion && options && options.seenVersion !== currentVersion && ALL_RELEASES.length > 0),
    markSeen: (version: string) => save({ seenVersion: version }),
    setAutoOpen: (autoOpen: boolean) => save({ autoOpen }),
  }
}
