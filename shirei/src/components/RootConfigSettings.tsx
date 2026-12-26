import { useId, useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type { ConfigLocation } from "../bindings/ConfigLocation"
import type { Root } from "../bindings/Root"
import {
  ignoreGlobs,
  orphanedEntries,
  queryKeys,
  relinkEntry,
  removeEntrySettings,
  setConfigLocation,
  setIgnoreGlobs,
} from "../api"
import { describeConfigError, type ErrorDescription } from "../errors"
import { strings } from "../strings"
import { Button } from "./Button"
import { ConfirmButton } from "./ConfirmButton"
import { Checkbox, TextArea } from "./Field"
import { Menu } from "./Menu"
import { Modal } from "./Modal"
import { StatusMessage } from "./StatusMessage"
import { Tooltip } from "./Tooltip"

/** The part of a root's card that lives in its config: Ignore Globs, Keep Config in the App, and the settings left
 * without an entry, with Relink and Remove. */
export function RootConfigSettings({ root }: { root: Root }) {
  const queryClient = useQueryClient()
  const globsQuery = useQuery({ queryKey: [...queryKeys.ignoreGlobs, root.id], queryFn: () => ignoreGlobs(root.id) })
  const orphans =
    useQuery({ queryKey: [...queryKeys.orphanedEntries, root.id], queryFn: () => orphanedEntries(root.id) }).data ?? []
  const [error, setError] = useState<ErrorDescription | null>(null)
  /** Moving the config found one in both places: which to keep is asked. */
  const [askingWhichToKeep, setAskingWhichToKeep] = useState<ConfigLocation | null>(null)

  const change = async (action: () => Promise<unknown>) => {
    setError(null)
    try {
      await action()
    } catch (failure) {
      setError(describeConfigError(failure))
    }
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.roots }),
      queryClient.invalidateQueries({ queryKey: [...queryKeys.ignoreGlobs, root.id] }),
      queryClient.invalidateQueries({ queryKey: [...queryKeys.orphanedEntries, root.id] }),
    ])
  }

  const moveConfig = async (location: ConfigLocation, keep: ConfigLocation | null) => {
    setAskingWhichToKeep(null)
    await change(async () => {
      try {
        await setConfigLocation(root.id, location, keep)
      } catch (failure) {
        if (typeof failure === "object" && failure !== null && "kind" in failure && failure.kind === "bothExist") {
          setAskingWhichToKeep(location)
          return
        }
        throw failure
      }
    })
  }

  return (
    <div className="flex flex-col gap-3 border-t border-line pt-3 text-xs">
      {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      {globsQuery.data && (
        <IgnoreGlobsField
          globs={globsQuery.data}
          onSave={(globs) => void change(() => setIgnoreGlobs(root.id, globs))}
        />
      )}
      <Tooltip label={strings.roots.keepConfigInAppHint} className="flex w-fit">
        <Checkbox
          label={strings.roots.keepConfigInApp}
          checked={root.configLocation === "inApp"}
          onChange={(inApp) => void moveConfig(inApp ? "inApp" : "inRoot", null)}
        />
      </Tooltip>
      {orphans.length > 0 && (
        <section className="flex flex-col gap-1.5">
          <h3 className="font-semibold text-fg-secondary">{strings.roots.orphans}</h3>
          <p className="text-fg-muted">{strings.roots.orphansHint}</p>
          <ul className="flex flex-col gap-1">
            {orphans.map((orphan) => (
              <li key={orphan.key} className="flex items-center gap-2">
                <Tooltip label={orphan.key} onlyWhenTruncated className="flex min-w-0 flex-1">
                  <span className="min-w-0 flex-1 truncate font-mono select-text">{orphan.key}</span>
                </Tooltip>
                {orphan.candidates.length > 0 && (
                  <Menu
                    label={strings.roots.relink}
                    items={orphan.candidates.map((candidate) => ({
                      label: strings.roots.relinkTo(candidate),
                      onSelect: () => void change(() => relinkEntry(root.id, orphan.key, candidate)),
                    }))}
                  />
                )}
                <ConfirmButton
                  label={strings.roots.removeSettings}
                  confirmLabel={strings.roots.confirmRemove}
                  onConfirm={() => void change(() => removeEntrySettings(root.id, orphan.key))}
                />
              </li>
            ))}
          </ul>
        </section>
      )}
      {askingWhichToKeep && (
        <Modal
          title={strings.config.bothExist.title}
          onClose={() => setAskingWhichToKeep(null)}
          actions={
            <>
              <Button variant="ghost" onClick={() => setAskingWhichToKeep(null)}>
                {strings.config.bothExist.cancel}
              </Button>
              <Button variant="secondary" onClick={() => void moveConfig(askingWhichToKeep, "inApp")}>
                {strings.config.bothExist.keepApp}
              </Button>
              <Button variant="primary" onClick={() => void moveConfig(askingWhichToKeep, "inRoot")}>
                {strings.config.bothExist.keepRoot}
              </Button>
            </>
          }
        >
          <p className="text-sm text-fg-secondary">{strings.config.bothExist.body}</p>
        </Modal>
      )}
    </div>
  )
}

/** Ignore Globs, one per line, saved when the field is left. It follows a hand edit of the config. */
function IgnoreGlobsField({ globs, onSave }: { globs: string[]; onSave: (globs: string[]) => void }) {
  const id = useId()
  const joined = globs.join("\n")
  const [typed, setTyped] = useState(joined)
  const [saved, setSaved] = useState(joined)
  if (saved !== joined) {
    setSaved(joined)
    setTyped(joined)
  }
  const lines = (text: string) =>
    text
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line !== "")
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={id} className="font-medium">
        {strings.roots.ignoreGlobs}
      </label>
      <TextArea
        id={id}
        rows={Math.min(Math.max(lines(typed).length + 1, 2), 8)}
        value={typed}
        onChange={(event) => setTyped(event.target.value)}
        onBlur={() => {
          if (lines(typed).join("\n") !== joined) onSave(lines(typed))
        }}
        className="font-mono text-xs"
      />
      <p className="text-fg-muted">{strings.roots.ignoreGlobsHint}</p>
    </div>
  )
}
