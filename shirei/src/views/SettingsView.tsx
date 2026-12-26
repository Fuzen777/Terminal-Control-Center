import { useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import type { Root } from "../bindings/Root"
import type { RootChanges } from "../bindings/RootChanges"
import { queryKeys, removeRoot, updateRoot } from "../api"
import { AboutSection } from "../components/AboutSection"
import { AppearanceSection } from "../components/AppearanceSection"
import { BackgroundSection } from "../components/BackgroundSection"
import { Button } from "../components/Button"
import { Card } from "../components/Card"
import { ConfirmButton } from "../components/ConfirmButton"
import { NotificationsSection } from "../components/NotificationsSection"
import { RootConfigSettings } from "../components/RootConfigSettings"
import { RunsSection } from "../components/RunsSection"
import { Checkbox, TextInput } from "../components/Field"
import { Page } from "../components/Page"
import { Section } from "../components/Section"
import { SourcesSettings } from "../components/SourcesSettings"
import { SegmentedControl } from "../components/SegmentedControl"
import { StatusMessage } from "../components/StatusMessage"
import { Tooltip } from "../components/Tooltip"
import { describeRootError, type ErrorDescription } from "../errors"
import { strings } from "../strings"

/** Project Depth's choices: 0 to 4 (`MAX_PROJECT_DEPTH` in roots.rs), then All. */
const PROJECT_DEPTHS = ["0", "1", "2", "3", "4", "all"] as const
type ProjectDepthChoice = (typeof PROJECT_DEPTHS)[number]
/** How All is stored (`ALL_PROJECT_DEPTH` in roots.rs); the core reads any depth above 4 as All. */
const ALL_PROJECT_DEPTH = 100

function depthChoice(depth: number): ProjectDepthChoice {
  return depth > 4 ? "all" : (String(depth) as ProjectDepthChoice)
}

interface SettingsViewProps {
  roots: readonly Root[]
  onAddFolder: () => void
  adding: boolean
  addError: ErrorDescription | null
  onOpenWhatsNew: () => void
}

/** Settings: the roots, the sources, runs, background, notifications and appearance, each saved the moment it changes, then About. */
export function SettingsView({ roots, onAddFolder, adding, addError, onOpenWhatsNew }: SettingsViewProps) {
  const queryClient = useQueryClient()
  const [error, setError] = useState<ErrorDescription | null>(null)

  const change = async (action: () => Promise<unknown>) => {
    setError(null)
    try {
      await action()
    } catch (failure) {
      setError(describeRootError(failure))
    }
    await queryClient.invalidateQueries({ queryKey: queryKeys.roots })
  }

  const shownError = error ?? addError
  return (
    <Page title={strings.places.settings} narrow>
      <div className="flex flex-col gap-6">
        <Section
          title={strings.roots.title}
          actions={
            <Button size="sm" variant="primary" loading={adding} onClick={onAddFolder}>
              {strings.roots.addFolder}
            </Button>
          }
        >
          {shownError && <StatusMessage tone="danger" message={shownError.message} detail={shownError.detail} />}
          {roots.length === 0 ? (
            <p className="text-fg-muted">{strings.roots.none}</p>
          ) : (
            roots.map((root) => (
              <RootCard
                key={root.id}
                root={root}
                onChange={(changes) => void change(() => updateRoot(root.id, changes))}
                onRemove={() => void change(() => removeRoot(root.id))}
              />
            ))
          )}
        </Section>
        <SourcesSettings />
        <RunsSection />
        <BackgroundSection />
        <NotificationsSection />
        <AppearanceSection />
        <AboutSection onOpenWhatsNew={onOpenWhatsNew} />
      </div>
    </Page>
  )
}

interface RootCardProps {
  root: Root
  onChange: (changes: RootChanges) => void
  onRemove: () => void
}

/** A root's settings: its name (saved when the field is left), Enabled, Project Depth, and Remove. */
function RootCard({ root, onChange, onRemove }: RootCardProps) {
  const [name, setName] = useState(root.name)
  const [savedName, setSavedName] = useState(root.name)
  // The name as saved changed elsewhere (emptied back to the folder's name): the field follows it.
  if (savedName !== root.name) {
    setSavedName(root.name)
    setName(root.name)
  }
  const current: RootChanges = { name: root.name, enabled: root.enabled, projectDepth: root.projectDepth }
  const nameId = `root-name-${root.id}`

  const saveName = () => {
    if (name.trim() !== root.name) onChange({ ...current, name })
  }

  return (
    <Card className="flex flex-col gap-3 p-4">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <label htmlFor={nameId} className="sr-only">
          {strings.roots.name}
        </label>
        <TextInput
          id={nameId}
          value={name}
          onChange={(event) => setName(event.target.value)}
          onBlur={saveName}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur()
            if (event.key === "Escape" && name !== root.name) {
              // Puts the name back; Escape goes no further (it would hide the window).
              event.stopPropagation()
              setName(root.name)
            }
          }}
          className="h-7 w-56 text-sm font-medium"
        />
        <Tooltip label={root.path} onlyWhenTruncated className="flex min-w-0 flex-1">
          <span className="min-w-0 flex-1 truncate font-mono text-xs text-fg-muted select-text">{root.path}</span>
        </Tooltip>
      </div>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-2 text-xs">
        <Checkbox label={strings.roots.enabled} checked={root.enabled} onChange={(enabled) => onChange({ ...current, enabled })} />
        <div className="flex items-center gap-2">
          <Tooltip label={strings.roots.projectDepthHint}>
            <span>{strings.roots.projectDepth}</span>
          </Tooltip>
          <SegmentedControl
            label={strings.roots.projectDepth}
            options={PROJECT_DEPTHS.map((depth) => ({
              value: depth,
              label: depth === "all" ? strings.roots.allDepths : depth,
            }))}
            value={depthChoice(root.projectDepth)}
            onChange={(depth) =>
              onChange({ ...current, projectDepth: depth === "all" ? ALL_PROJECT_DEPTH : Number(depth) })
            }
          />
        </div>
        <div className="ml-auto">
          <ConfirmButton label={strings.roots.remove} confirmLabel={strings.roots.confirmRemove} onConfirm={onRemove} />
        </div>
      </div>
      <RootConfigSettings root={root} />
    </Card>
  )
}
