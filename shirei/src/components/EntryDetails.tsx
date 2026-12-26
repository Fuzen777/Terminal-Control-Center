import { useId, useState } from "react"
import {
  AlertTriangle,
  Bookmark,
  ChevronDown,
  ChevronRight,
  CircleArrowOutUpRight,
  ClipboardCopy,
  CopyPlus,
  FilePen,
  FolderOpen,
  Minus,
  Plus,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Star,
  Terminal,
} from "lucide-react"
import { keepPreviousData, useQuery } from "@tanstack/react-query"
import type { Entry } from "../bindings/Entry"
import type { EntrySetting } from "../bindings/EntrySetting"
import type { PastRun } from "../bindings/PastRun"
import type { PowerShellParameter } from "../bindings/PowerShellParameter"
import type { RegistryChangeSummary } from "../bindings/RegistryChangeSummary"
import type { ResolvedVirtualFolder } from "../bindings/ResolvedVirtualFolder"
import { entryCommandLine, entryDetails, queryKeys } from "../api"
import { formatDuration, formatTimeAgo } from "../duration"
import type { ErrorDescription } from "../errors"
import { type EntryVisual, providerDefaultIcon } from "../icons"
import { entryId } from "../places"
import { canRun, providerIcons, providerLabel, runLabel } from "../providers"
import { runStatus } from "../runStatus"
import {
  hasCustomSettings,
  parsePowerShellArgs,
  readDetailsSections,
  saveDetailsSections,
  updatePowerShellSwitch,
  updatePowerShellValue,
  workingFolderLabel,
  type DetailsSections,
} from "../scriptArgs"
import { strings } from "../strings"
import { Button } from "./Button"
import { Card } from "./Card"
import { EntryIcon } from "./EntryIcon"
import { EntrySettingsForm } from "./EntrySettingsForm"
import { Field, TextInput } from "./Field"
import { IconButton } from "./IconButton"
import { Menu, type MenuItem } from "./Menu"
import { Modal } from "./Modal"
import { RegistryStatusBadge } from "./RegistryStatusBadge"
import { StatusMessage } from "./StatusMessage"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

interface EntryDetailsProps {
  entry: Entry
  visual: EntryVisual
  /** The entry's name line: "Apps › Tsundoku › Check". */
  title: string
  /** The Arguments field's text as typed; none until it's changed, when it shows the last run's arguments. */
  draft: string | undefined
  onDraftChange: (text: string) => void
  /** Whether clicking Run focuses an existing run tab instead of starting/asking. */
  showRun: boolean
  /** Whether Run was pressed once on an entry that asks first, and now asks to be pressed again. */
  confirming: boolean
  onRun: () => void
  onRunAnother: () => void
  onToggleFavorite: () => void
  onSetting: (setting: EntrySetting) => void
  onSavePreset: (name: string, args: string) => void
  onRemovePreset: (name: string) => void
  /** A custom command's Edit Command…. */
  onEditCommand: () => void
  onOpenInEditor: () => void
  onRevealInFolder: () => void
  onCopyCommand: () => void
  /** A registry file's Undo Last Apply. */
  onUndoApply: () => void
  onChangeIcon: () => void
  onResetIcon: () => void
  virtualFolders: readonly ResolvedVirtualFolder[]
  onManageVirtualFolders: () => void
  /** Why the last action on it failed. */
  failure: ErrorDescription | null
  now: number
}

/** The selected entry inside the tall right-side Details inspector: pinned compact header and quick actions above a
 * single scrolling column with an anchored `+/-` description toggle, execution context banner, arguments and script
 * guidance, virtual folders, compact command line + path toggle, past runs, and collapsible Settings and wrapped
 * Source Preview sections. */
export function EntryDetails({
  entry,
  visual,
  title,
  draft,
  onDraftChange,
  showRun,
  confirming,
  onRun,
  onRunAnother,
  onToggleFavorite,
  onSetting,
  onSavePreset,
  onRemovePreset,
  onEditCommand,
  onOpenInEditor,
  onRevealInFolder,
  onCopyCommand,
  onUndoApply,
  onChangeIcon,
  onResetIcon,
  virtualFolders,
  onManageVirtualFolders,
  failure,
  now,
}: EntryDetailsProps) {
  const id = entryId(entry.key)
  const ProviderIcon = providerIcons[entry.provider]
  const memberFolders = virtualFolders.filter((folder) => folder.entries.some((key) => entryId(key) === id))
  const argumentsField = useId()
  const detailsQuery = useQuery({ queryKey: [...queryKeys.entryDetails, id], queryFn: () => entryDetails(entry.key) })
  const details = detailsQuery.data
  const commandLine = useQuery({
    queryKey: [...queryKeys.commandLine, id, draft ?? null],
    queryFn: () => entryCommandLine(entry.key, draft ?? null),
    placeholderData: keepPreviousData,
    retry: false,
  })
  const argumentsText = draft ?? details?.history.lastArguments ?? ""
  const [namingPreset, setNamingPreset] = useState(false)
  const [expandedDescriptionId, setExpandedDescriptionId] = useState<string | null>(null)
  const [pathVisibleId, setPathVisibleId] = useState<string | null>(null)
  const [sections, setSections] = useState<DetailsSections>(() => readDetailsSections())

  const isCommand = entry.command !== null
  const isRegistry = entry.provider === "registry"
  const customized = hasCustomSettings(entry)
  const descriptionExpanded = expandedDescriptionId === id
  const pathVisible = pathVisibleId === id
  const hasMoreDescription =
    entry.description !== "" && (entry.description !== entry.summary || entry.description.includes("\n"))
  const runtime = resolveRuntime(entry)
  const folder = workingFolderLabel(entry, details?.path)
  const guidance = details?.guidance
  const source = details?.source ?? null
  const sourceLines = source && source.text !== "" ? source.text.split("\n") : []
  const fileLabel = isCommand ? strings.details.inlineCommand : (entry.key.path.split("/").pop() ?? entry.key.path)

  const toggleSection = (section: keyof DetailsSections) => {
    const next = { ...sections, [section]: !sections[section] }
    setSections(next)
    saveDetailsSections(next)
  }

  const presetItems: MenuItem[] = [
    ...entry.presets.map((preset) => ({ label: preset.name, onSelect: () => onDraftChange(preset.args) })),
    { label: strings.presets.saveAsPreset, onSelect: () => setNamingPreset(true) },
    ...entry.presets.map((preset) => ({
      label: strings.presets.remove(preset.name),
      danger: true,
      onSelect: () => onRemovePreset(preset.name),
    })),
  ]

  return (
    <Card className="flex min-h-0 flex-1 flex-col overflow-hidden">
      <header className="flex shrink-0 flex-col gap-2 border-b border-line px-4 py-3">
        <div className="flex items-start gap-2.5">
          <EntryIcon
            icon={visual.primary}
            subBadge={visual.subBadge}
            fallbackIcon={providerDefaultIcon(entry.provider)}
            provider={entry.provider}
            size="md"
            tooltip={strings.icons.changeIcon}
            onClick={onChangeIcon}
          />
          <div className="min-w-0 flex-1">
            <Tooltip label={title} onlyWhenTruncated className="flex min-w-0">
              <h2 className="truncate text-sm font-semibold text-fg">{title}</h2>
            </Tooltip>
            <div className="mt-1 flex flex-wrap items-center gap-1.5">
              <span className="inline-flex items-center gap-1 rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-secondary">
                <ProviderIcon size={12} className="shrink-0 text-fg-muted" />
                {providerLabel(entry.provider)}
              </span>
              {entry.registryStatus !== null && <RegistryStatusBadge status={entry.registryStatus} />}
              {customized && (
                <Tooltip label={strings.details.customizedHint}>
                  <span className="rounded border border-accent-tint-border bg-accent-tint px-1.5 py-0.5 text-[11px] text-accent">
                    {strings.details.customized}
                  </span>
                </Tooltip>
              )}
            </div>
          </div>
          <div className="flex shrink-0 items-center gap-1">
            <IconButton
              label={entry.favorite ? strings.entry.removeFromFavorites : strings.entry.addToFavorites}
              icon={Star}
              filled={entry.favorite}
              aria-pressed={entry.favorite}
              onClick={onToggleFavorite}
              className={entry.favorite ? "text-accent hover:text-accent-hover" : "text-fg-muted hover:text-fg"}
            />
            {!canRun(entry) ? null : confirming ? (
              <Button variant="danger" size="sm" data-confirm-run onClick={onRun}>
                {strings.entry.confirmRun}
              </Button>
            ) : (
              <Button variant="primary" size="sm" data-confirm-run onClick={onRun}>
                {showRun ? strings.entry.showRun : runLabel(entry)}
              </Button>
            )}
          </div>
        </div>
        {confirming && <p className="text-xs text-fg-secondary">{strings.entry.pressEnterAgain}</p>}
        <div className="flex flex-wrap items-center gap-1.5">
          {isCommand ? (
            <Button variant="secondary" size="sm" onClick={onEditCommand}>
              <Terminal size={13} className="shrink-0 text-fg-secondary" />
              {strings.entry.editCommand}
            </Button>
          ) : (
            <Button variant="secondary" size="sm" onClick={onOpenInEditor}>
              <FilePen size={13} className="shrink-0 text-fg-secondary" />
              {strings.entry.openInEditor}
            </Button>
          )}
          <Button variant="secondary" size="sm" onClick={onRevealInFolder}>
            <FolderOpen size={13} className="shrink-0 text-fg-secondary" />
            {strings.entry.revealInFolder}
          </Button>
          <Button variant="secondary" size="sm" onClick={onCopyCommand}>
            <ClipboardCopy size={13} className="shrink-0 text-fg-secondary" />
            {strings.entry.copyCommand}
          </Button>
          {canRun(entry) && !isRegistry && (
            <Button variant="secondary" size="sm" onClick={onRunAnother}>
              <CopyPlus size={13} className="shrink-0 text-fg-secondary" />
              {strings.entry.runAnother}
            </Button>
          )}
          {details?.canUndo && (
            <Button variant="secondary" size="sm" onClick={onUndoApply}>
              <RotateCcw size={13} className="shrink-0 text-fg-secondary" />
              {strings.entry.undoLastApply}
            </Button>
          )}
        </div>
      </header>

      <div className="flex min-h-0 flex-1 flex-col gap-3.5 overflow-y-auto px-4 py-3 [scrollbar-gutter:stable]">
        {failure && <StatusMessage tone="danger" message={failure.message} detail={failure.detail} />}

        {entry.description && (
          <div className="flex items-start gap-2">
            {hasMoreDescription && (
              <Tooltip label={descriptionExpanded ? strings.details.collapseDescription : strings.details.expandDescription}>
                <button
                  type="button"
                  aria-expanded={descriptionExpanded}
                  aria-label={descriptionExpanded ? strings.details.collapseDescription : strings.details.expandDescription}
                  onClick={() => setExpandedDescriptionId(descriptionExpanded ? null : id)}
                  className="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded border border-line bg-input text-fg-secondary transition-colors hover:bg-input-hover hover:text-fg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
                >
                  {descriptionExpanded ? <Minus size={11} /> : <Plus size={11} />}
                </button>
              </Tooltip>
            )}
            <p className="min-w-0 flex-1 text-xs leading-relaxed whitespace-pre-line text-fg-secondary select-text">
              {hasMoreDescription && !descriptionExpanded ? entry.summary : entry.description}
            </p>
          </div>
        )}

        <ExecutionSummaryBanner
          entry={entry}
          runtime={runtime}
          folder={folder}
          canUndo={details?.canUndo ?? false}
        />

        {!isRegistry ? (
          <div className="flex flex-col gap-2">
            <Field label={strings.details.arguments} hint={strings.details.argumentsHint} htmlFor={argumentsField}>
              <div className="flex items-center gap-1">
                <TextInput
                  id={argumentsField}
                  value={argumentsText}
                  placeholder={strings.details.argumentsPlaceholder}
                  onChange={(event) => onDraftChange(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") {
                      event.preventDefault()
                      onRun()
                    }
                  }}
                  className="h-7 min-w-0 flex-1 font-mono text-xs"
                />
                {!isCommand && <Menu label={strings.presets.menu} icon={Bookmark} items={presetItems} />}
              </div>
            </Field>

            {entry.presets.length > 0 && (
              <div className="flex flex-wrap items-center gap-1.5" aria-label={strings.details.presets}>
                {entry.presets.map((preset) => {
                  const active = argumentsText.trim() === preset.args.trim()
                  return (
                    <Tooltip key={preset.name} label={preset.args}>
                      <button
                        type="button"
                        onClick={() => onDraftChange(preset.args)}
                        className={classes(
                          "max-w-full truncate rounded border px-2 py-0.5 text-[11px] transition-colors focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent",
                          active
                            ? "border-accent-tint-border bg-accent-tint text-accent"
                            : "border-line bg-input text-fg-secondary hover:bg-input-hover hover:text-fg",
                        )}
                      >
                        {preset.name}
                      </button>
                    </Tooltip>
                  )
                })}
              </div>
            )}

            {guidance?.kind === "powerShell" && guidance.parameters.length > 0 && (
              <PowerShellParametersSection
                parameters={guidance.parameters}
                argumentsText={argumentsText}
                onChange={onDraftChange}
              />
            )}

            {guidance?.kind === "batch" && guidance.hints.length > 0 && (
              <section className="flex flex-col gap-1.5 rounded-md border border-line bg-surface px-2.5 py-2">
                <div className="flex items-center justify-between gap-2">
                  <h3 className="text-[11px] font-semibold text-fg-secondary">{strings.details.batchParameters}</h3>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {guidance.hints.map((hint) => (
                    <span
                      key={hint.token}
                      className="inline-flex items-center gap-1 rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-secondary"
                    >
                      <code className="font-mono text-fg">{hint.token}</code>
                      {(hint.label || hint.token === "%*") && (
                        <span className="text-fg-muted">
                          {hint.label ?? strings.details.batchRestLabel}
                        </span>
                      )}
                    </span>
                  ))}
                </div>
                <p className="text-[11px] text-fg-muted">{strings.details.batchParametersHint}</p>
              </section>
            )}
          </div>
        ) : (
          guidance?.kind === "registry" &&
          guidance.changes.length > 0 && (
            <RegistryChangesSection changes={guidance.changes} totalChanges={guidance.totalChanges} />
          )
        )}

        <div className="flex flex-wrap items-center gap-1.5 text-xs">
          <span className="text-fg-muted">{strings.details.virtualFolders}</span>
          {memberFolders.length > 0 ? (
            memberFolders.map((item) => (
              <span
                key={item.id}
                className="rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-secondary"
              >
                {item.name}
              </span>
            ))
          ) : (
            <span className="text-fg-muted">{strings.details.noVirtualFolders}</span>
          )}
          <Button variant="ghost" size="sm" className="h-6! px-2! text-xs" onClick={onManageVirtualFolders}>
            {strings.virtualFolders.manage}
          </Button>
        </div>

        <section className="flex flex-col gap-1">
          <div className="flex items-center justify-between gap-2">
            <h3 className="text-xs font-semibold text-fg-secondary">{strings.details.commandLine}</h3>
            <Button
              variant="ghost"
              size="sm"
              className="h-6! px-2! text-[11px] text-fg-muted hover:text-fg"
              onClick={() => setPathVisibleId(pathVisible ? null : id)}
            >
              {pathVisible ? strings.details.hidePath : strings.details.showPath}
            </Button>
          </div>
          <div className="rounded border border-line bg-surface px-2.5 py-1.5 font-mono text-[11px] leading-relaxed break-all text-fg select-text">
            {commandLine.data ?? ""}
          </div>
          {pathVisible && (
            <div className="mt-1 flex flex-col gap-0.5 rounded border border-line bg-surface px-2.5 py-1.5">
              <span className="text-[11px] text-fg-muted">{strings.details.path}</span>
              <span className="font-mono text-[11px] break-all text-fg-secondary select-text">
                {details?.path ?? entry.key.path}
              </span>
            </div>
          )}
        </section>

        <section className="flex flex-col gap-1">
          <h3 className="text-xs font-semibold text-fg-secondary">{strings.details.lastRuns}</h3>
          {details && details.history.runs.length > 0 ? (
            <ul className="flex flex-col gap-1">
              {details.history.runs.map((run) => (
                <PastRunLine
                  key={run.startedAt}
                  run={run}
                  now={now}
                  canUseArgs={!isRegistry}
                  onUseArgs={onDraftChange}
                />
              ))}
            </ul>
          ) : (
            <p className="text-xs text-fg-muted">{strings.details.neverRun}</p>
          )}
        </section>

        <section className="border-t border-line pt-2.5">
          <button
            type="button"
            aria-expanded={sections.settings}
            onClick={() => toggleSection("settings")}
            className="flex w-full items-center justify-between gap-2 rounded py-1 text-left text-xs font-semibold text-fg-secondary transition-colors hover:text-fg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
          >
            <span className="flex items-center gap-1.5">
              {sections.settings ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
              {strings.entrySettings.title}
            </span>
            {customized && (
              <span className="flex items-center gap-1.5 text-[11px] font-normal text-accent">
                <span className="h-1.5 w-1.5 rounded-full bg-accent" aria-hidden="true" />
                {strings.details.customized}
              </span>
            )}
          </button>
          {sections.settings && (
            <div className="pt-2">
              <EntrySettingsForm
                entry={entry}
                currentIcon={visual.primary}
                onChangeIcon={onChangeIcon}
                onResetIcon={onResetIcon}
                onChange={onSetting}
                hideTitle
              />
            </div>
          )}
        </section>

        <section className="border-t border-line pt-2.5">
          <button
            type="button"
            aria-expanded={sections.source}
            onClick={() => toggleSection("source")}
            className="flex w-full items-center justify-between gap-2 rounded py-1 text-left text-xs font-semibold text-fg-secondary transition-colors hover:text-fg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
          >
            <span className="flex items-center gap-1.5">
              {sections.source ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
              {strings.details.sourcePreview}
            </span>
            {source && (
              <span className="text-[11px] font-normal text-fg-muted tabular-nums">
                {strings.details.lineCount(source.lineCount, source.truncated)}
              </span>
            )}
          </button>
          {sections.source && (
            <div className="mt-2 overflow-hidden rounded-md border border-line bg-surface">
              <div className="flex items-center justify-between gap-2 border-b border-line px-2.5 py-1.5">
                <Tooltip label={fileLabel} onlyWhenTruncated className="flex min-w-0">
                  <span className="truncate font-mono text-[11px] text-fg-secondary">{fileLabel}</span>
                </Tooltip>
                <Button
                  variant="ghost"
                  size="sm"
                  className="h-6! shrink-0 px-2! text-[11px]"
                  onClick={isCommand ? onEditCommand : onOpenInEditor}
                >
                  {isCommand ? strings.entry.editCommand : strings.entry.openInEditor}
                </Button>
              </div>
              {source === null ? (
                <p className="px-2.5 py-3 text-xs text-fg-muted">{strings.details.sourceUnavailable}</p>
              ) : sourceLines.length === 0 ? (
                <p className="px-2.5 py-3 text-xs text-fg-muted">{strings.details.sourceEmpty}</p>
              ) : (
                <div className="max-h-72 overflow-x-hidden overflow-y-auto py-1.5 font-mono text-[11px] leading-relaxed select-text">
                  {sourceLines.map((line, index) => (
                    <div key={index} className="grid grid-cols-[2.5rem_minmax(0,1fr)] gap-2 px-2.5">
                      <span className="text-right text-fg-muted tabular-nums select-none">{index + 1}</span>
                      <code className="min-w-0 whitespace-pre-wrap break-words [overflow-wrap:anywhere] text-fg">
                        {line || "\u00A0"}
                      </code>
                    </div>
                  ))}
                </div>
              )}
              {source?.truncated && (
                <p className="border-t border-line px-2.5 py-1.5 text-[11px] text-fg-muted">
                  {strings.details.sourceTruncated}
                </p>
              )}
            </div>
          )}
        </section>
      </div>

      {namingPreset && (
        <PresetDialog
          onSave={(name) => {
            setNamingPreset(false)
            onSavePreset(name, argumentsText)
          }}
          onClose={() => setNamingPreset(false)}
        />
      )}
    </Card>
  )
}

function resolveRuntime(entry: Entry): string {
  if (entry.settings.interpreter && entry.settings.interpreter.trim() !== "") {
    return entry.settings.interpreter.trim()
  }
  const runtimes = strings.details.defaultRuntimes
  switch (entry.provider) {
    case "powerShell":
      return runtimes.powerShell
    case "batch":
      return runtimes.batch
    case "registry":
      return runtimes.registry
    case "vbScript":
      return entry.mode === "detached" ? runtimes.vbScriptDetached : runtimes.vbScriptTerminal
    case "autoHotkey":
      return runtimes.autoHotkey
    case "bash":
      return runtimes.bash
    case "python":
      return runtimes.python
    case "npm":
      return runtimes.npm
    case "cargo":
      return runtimes.cargo
    case "dotNet":
      return runtimes.dotNet
    case "custom":
      return runtimes.custom
  }
}

function ExecutionSummaryBanner({
  entry,
  runtime,
  folder,
  canUndo,
}: {
  entry: Entry
  runtime: string
  folder: { display: string; full: string }
  canUndo: boolean
}) {
  const showRegistryNote = entry.provider === "registry" && entry.registryStatus !== "nothingToApply"
  return (
    <section className="flex flex-col gap-1.5 rounded-md border border-line bg-surface px-2.5 py-2 text-xs">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <span className="inline-flex items-center gap-1">
          <span className="text-fg-muted">{strings.details.runtime}</span>
          <code className="font-mono text-[11px] text-fg">{runtime}</code>
        </span>
        <Tooltip label={folder.full} className="flex min-w-0 max-w-full">
          <span className="inline-flex min-w-0 items-center gap-1">
            <span className="shrink-0 text-fg-muted">{strings.details.folder}</span>
            <code className="truncate font-mono text-[11px] text-fg">{folder.display}</code>
          </span>
        </Tooltip>
        <Tooltip label={strings.details.modeHints[entry.mode]}>
          <span
            className={classes(
              "inline-flex items-center gap-1 rounded border px-1.5 py-0.5 text-[11px]",
              entry.mode === "elevated"
                ? "border-line bg-input text-warning"
                : entry.mode === "detached"
                  ? "border-line bg-input text-fg-secondary"
                  : "border-line bg-input text-fg",
            )}
          >
            {entry.mode === "elevated" && <ShieldAlert size={11} className="shrink-0" />}
            {entry.mode === "detached" && <CircleArrowOutUpRight size={11} className="shrink-0" />}
            {strings.entrySettings.modes[entry.mode]}
          </span>
        </Tooltip>
      </div>
      {(entry.confirm || entry.ongoing || showRegistryNote) && (
        <div className="flex flex-col gap-1 border-t border-line pt-1.5 text-[11px]">
          {entry.confirm && (
            <p className="flex items-center gap-1.5 text-warning">
              <AlertTriangle size={12} className="shrink-0" />
              {strings.details.confirmCallout}
            </p>
          )}
          {entry.ongoing && (
            <p className="flex items-center gap-1.5 text-fg-secondary">
              <RefreshCw size={12} className="shrink-0" />
              {strings.details.ongoingCallout}
            </p>
          )}
          {showRegistryNote && (
            <p className="flex items-center gap-1.5 text-fg-secondary">
              <ShieldCheck size={12} className="shrink-0 text-accent" />
              {canUndo ? strings.details.registryUndoReady : strings.details.registrySnapshotNote}
            </p>
          )}
        </div>
      )}
    </section>
  )
}

function PowerShellParametersSection({
  parameters,
  argumentsText,
  onChange,
}: {
  parameters: readonly PowerShellParameter[]
  argumentsText: string
  onChange: (next: string) => void
}) {
  const baseId = useId()
  const parsed = parsePowerShellArgs(argumentsText, parameters)
  const switches = parameters.filter((param) => param.kind === "switch")
  const values = parameters.filter((param) => param.kind === "value")

  return (
    <section className="flex flex-col gap-2 rounded-md border border-line bg-surface p-2.5">
      <div className="flex flex-col gap-0.5">
        <h3 className="text-[11px] font-semibold text-fg-secondary">{strings.details.parameters}</h3>
        <p className="text-[11px] text-fg-muted">{strings.details.parametersHint}</p>
      </div>

      {switches.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {switches.map((param) => {
            const active = parsed.switches[param.name] === true
            return (
              <Tooltip key={param.name} label={param.description ?? ""}>
                <button
                  type="button"
                  aria-pressed={active}
                  onClick={() => onChange(updatePowerShellSwitch(argumentsText, param.name, !active))}
                  className={classes(
                    "rounded border px-2 py-0.5 font-mono text-[11px] transition-colors focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent",
                    active
                      ? "border-accent-tint-border bg-accent-tint text-accent"
                      : "border-line bg-input text-fg-secondary hover:bg-input-hover hover:text-fg",
                  )}
                >
                  -{param.name}
                </button>
              </Tooltip>
            )
          })}
        </div>
      )}

      {values.length > 0 && (
        <div className="flex flex-col gap-2">
          {values.map((param) => {
            const inputId = `${baseId}-${param.name}`
            const currentValue = parsed.values[param.name] ?? ""
            const placeholder = param.defaultValue
              ? strings.details.defaultPrefix(param.defaultValue)
              : (param.typeName ?? "")
            return (
              <div key={param.name} className="flex flex-col gap-1">
                <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
                  <label htmlFor={inputId} className="font-mono font-medium text-fg">
                    -{param.name}
                  </label>
                  {param.typeName && <span className="text-fg-muted">{param.typeName}</span>}
                  {param.mandatory && <span className="text-warning">{strings.details.required}</span>}
                </div>
                <TextInput
                  id={inputId}
                  value={currentValue}
                  placeholder={placeholder}
                  onChange={(event) => onChange(updatePowerShellValue(argumentsText, param.name, event.target.value, parameters))}
                  className="h-7 w-full font-mono text-xs"
                />
                {param.description && <p className="text-[11px] text-fg-muted">{param.description}</p>}
              </div>
            )
          })}
        </div>
      )}
    </section>
  )
}

function RegistryChangesSection({
  changes,
  totalChanges,
}: {
  changes: readonly RegistryChangeSummary[]
  totalChanges: number
}) {
  return (
    <section className="flex flex-col gap-2 rounded-md border border-line bg-surface p-2.5">
      <h3 className="text-[11px] font-semibold text-fg-secondary">{strings.details.registryChanges}</h3>
      <ul className="flex flex-col gap-1.5">
        {changes.map((change, index) => {
          const isDelete = change.action === "deleteKey" || change.action === "deleteValue"
          const displayName =
            change.valueName === null
              ? null
              : change.valueName === ""
                ? strings.registry.conflicts.defaultValue
                : change.valueName
          return (
            <li key={index} className="flex flex-col gap-0.5 border-b border-line pb-1.5 last:border-b-0 last:pb-0">
              <div className="flex items-start gap-1.5">
                <span
                  className={classes(
                    "shrink-0 rounded border border-line bg-input px-1.5 py-0.5 text-[10px] font-medium",
                    isDelete ? "text-danger" : "text-accent",
                  )}
                >
                  {strings.details.registryActions[change.action]}
                </span>
                <code className="min-w-0 font-mono text-[11px] break-all text-fg-secondary select-text">
                  {change.key}
                </code>
              </div>
              {displayName !== null && (
                <div className="pl-1 font-mono text-[11px] break-all text-fg select-text">
                  <span>{displayName}</span>
                  {change.valueData !== null && <span className="text-fg-muted"> = {change.valueData}</span>}
                </div>
              )}
            </li>
          )
        })}
      </ul>
      {totalChanges > changes.length && (
        <p className="text-[11px] text-fg-muted">
          {strings.details.registryChangesCount(changes.length, totalChanges)}
        </p>
      )}
    </section>
  )
}

/** One past run: how it went, when, how long it took, its arguments, and an optional Use Args action. */
function PastRunLine({
  run,
  now,
  canUseArgs,
  onUseArgs,
}: {
  run: PastRun
  now: number
  canUseArgs: boolean
  onUseArgs: (args: string) => void
}) {
  const status = runStatus(run.outcome, run.exitCode)
  const StatusIcon = status.icon
  return (
    <li className="flex items-center gap-2 text-xs text-fg-secondary tabular-nums">
      <StatusIcon size={14} aria-label={status.label} className={classes("shrink-0", status.className)} />
      <Tooltip label={new Date(run.startedAt).toLocaleString()}>
        <span className="shrink-0">{formatTimeAgo(run.startedAt, now)}</span>
      </Tooltip>
      {run.durationMs !== null && <span className="shrink-0 text-fg-muted">{formatDuration(run.durationMs)}</span>}
      {run.arguments && (
        <Tooltip label={run.arguments} onlyWhenTruncated className="flex min-w-0 flex-1">
          <span className="min-w-0 truncate font-mono text-fg-muted">{strings.details.withArguments(run.arguments)}</span>
        </Tooltip>
      )}
      {canUseArgs && run.arguments && (
        <Tooltip label={strings.details.useArgsHint}>
          <button
            type="button"
            onClick={() => onUseArgs(run.arguments)}
            className="ml-auto shrink-0 rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-secondary transition-colors hover:bg-input-hover hover:text-fg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
          >
            {strings.details.useArgs}
          </button>
        </Tooltip>
      )}
    </li>
  )
}

/** Save as Preset…: asks the preset's name; the arguments are the field's. */
function PresetDialog({ onSave, onClose }: { onSave: (name: string) => void; onClose: () => void }) {
  const [name, setName] = useState("")
  const nameField = useId()
  const formId = useId()
  return (
    <Modal
      title={strings.presets.saveAsPresetTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.commands.cancel}
          </Button>
          <Button variant="primary" type="submit" form={formId} disabled={name.trim() === ""}>
            {strings.presets.save}
          </Button>
        </>
      }
    >
      <form
        id={formId}
        className="text-sm"
        onSubmit={(event) => {
          event.preventDefault()
          if (name.trim() !== "") onSave(name.trim())
        }}
      >
        <Field label={strings.presets.name} htmlFor={nameField}>
          <TextInput id={nameField} value={name} onChange={(event) => setName(event.target.value)} />
        </Field>
      </form>
    </Modal>
  )
}
