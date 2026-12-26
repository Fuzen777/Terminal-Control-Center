import { useId, useState, type FormEvent } from "react"
import { useQueryClient } from "@tanstack/react-query"
import type { Entry } from "../bindings/Entry"
import type { ResolvedVirtualFolder } from "../bindings/ResolvedVirtualFolder"
import {
  createVirtualFolder,
  deleteVirtualFolder,
  queryKeys,
  renameVirtualFolder,
  setVirtualFolderEntry,
  updateVirtualFolder,
} from "../api"
import { describeVirtualFolderError, type ErrorDescription } from "../errors"
import { entryId } from "../places"
import { strings } from "../strings"
import { Button } from "./Button"
import { EntryIcon } from "./EntryIcon"
import { Checkbox, Field, TextArea, TextInput } from "./Field"
import { Modal } from "./Modal"
import { StatusMessage } from "./StatusMessage"

function parseRuleLines(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "")
}

interface VirtualFolderDialogProps {
  /** The folder to edit, or `null` to create a new virtual folder. */
  folder: ResolvedVirtualFolder | null
  onChangeIcon?: (folder: ResolvedVirtualFolder) => void
  onSaved?: (folder: ResolvedVirtualFolder) => void
  onClose: () => void
}

/** Create or Edit a virtual folder: Name and optional glob Pattern Rules (one per line). */
export function VirtualFolderDialog({ folder, onChangeIcon, onSaved, onClose }: VirtualFolderDialogProps) {
  const queryClient = useQueryClient()
  const [name, setName] = useState(folder?.name ?? "")
  const [rulesText, setRulesText] = useState((folder?.rules ?? []).join("\n"))
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const formId = useId()
  const nameId = useId()
  const rulesId = useId()
  const lineCount = parseRuleLines(rulesText).length

  const save = async (event: FormEvent) => {
    event.preventDefault()
    setSaving(true)
    setError(null)
    const draft = { name, rules: parseRuleLines(rulesText) }
    try {
      const saved = folder === null ? await createVirtualFolder(draft) : await updateVirtualFolder(folder.id, draft)
      await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
      onSaved?.(saved)
      onClose()
    } catch (failure) {
      setError(describeVirtualFolderError(failure))
    } finally {
      setSaving(false)
    }
  }

  return (
    <Modal
      title={folder === null ? strings.virtualFolders.newTitle : strings.virtualFolders.editTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.virtualFolders.cancel}
          </Button>
          <Button variant="primary" type="submit" form={formId} loading={saving}>
            {folder === null ? strings.virtualFolders.create : strings.virtualFolders.save}
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={(event) => void save(event)} className="flex flex-col gap-4 text-sm">
        <Field label={strings.virtualFolders.name} htmlFor={nameId}>
          <TextInput
            id={nameId}
            value={name}
            placeholder={strings.virtualFolders.namePlaceholder}
            onChange={(event) => setName(event.target.value)}
          />
        </Field>
        {folder && onChangeIcon && (
          <div className="flex items-center justify-between gap-3 rounded-md border border-line bg-input px-3 py-2 text-xs">
            <div className="flex items-center gap-2 text-fg-secondary">
              {folder.icon && <EntryIcon icon={folder.icon} size="xs" />}
              <span>{strings.entrySettings.icon}</span>
            </div>
            <Button variant="secondary" size="sm" type="button" onClick={() => onChangeIcon(folder)}>
              {strings.icons.changeIcon}
            </Button>
          </div>
        )}
        <Field label={strings.virtualFolders.rules} hint={strings.virtualFolders.rulesHint} htmlFor={rulesId}>
          <TextArea
            id={rulesId}
            rows={Math.min(Math.max(lineCount + 1, 3), 8)}
            value={rulesText}
            placeholder={strings.virtualFolders.rulesPlaceholder}
            onChange={(event) => setRulesText(event.target.value)}
            className="font-mono text-xs"
          />
        </Field>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </form>
    </Modal>
  )
}

interface RenameVirtualFolderDialogProps {
  folder: ResolvedVirtualFolder
  onClose: () => void
}

/** Rename a virtual folder without touching its rules or manual entries. */
export function RenameVirtualFolderDialog({ folder, onClose }: RenameVirtualFolderDialogProps) {
  const queryClient = useQueryClient()
  const [name, setName] = useState(folder.name)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const formId = useId()
  const nameId = useId()

  const save = async (event: FormEvent) => {
    event.preventDefault()
    setSaving(true)
    setError(null)
    try {
      await renameVirtualFolder(folder.id, name)
      await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
      onClose()
    } catch (failure) {
      setError(describeVirtualFolderError(failure))
    } finally {
      setSaving(false)
    }
  }

  return (
    <Modal
      title={strings.virtualFolders.renameTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.virtualFolders.cancel}
          </Button>
          <Button variant="primary" type="submit" form={formId} loading={saving}>
            {strings.virtualFolders.save}
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={(event) => void save(event)} className="flex flex-col gap-4 text-sm">
        <Field label={strings.virtualFolders.name} htmlFor={nameId}>
          <TextInput id={nameId} value={name} onChange={(event) => setName(event.target.value)} />
        </Field>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </form>
    </Modal>
  )
}

interface DeleteVirtualFolderDialogProps {
  folder: ResolvedVirtualFolder
  onClose: () => void
}

/** Confirm deleting a virtual folder. Only the folder is removed; scripts on disk are never touched. */
export function DeleteVirtualFolderDialog({ folder, onClose }: DeleteVirtualFolderDialogProps) {
  const queryClient = useQueryClient()
  const [deleting, setDeleting] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)

  const confirmDelete = async () => {
    setDeleting(true)
    setError(null)
    try {
      await deleteVirtualFolder(folder.id)
      await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
      onClose()
    } catch (failure) {
      setError(describeVirtualFolderError(failure))
    } finally {
      setDeleting(false)
    }
  }

  return (
    <Modal
      title={strings.virtualFolders.deleteTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.virtualFolders.cancel}
          </Button>
          <Button variant="danger" loading={deleting} onClick={() => void confirmDelete()}>
            {strings.virtualFolders.delete}
          </Button>
        </>
      }
    >
      <p className="text-sm text-fg-secondary">{strings.virtualFolders.deleteBody(folder.name)}</p>
      {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
    </Modal>
  )
}

interface AssignVirtualFoldersDialogProps {
  entry: Entry
  entryTitle: string
  folders: readonly ResolvedVirtualFolder[]
  onNewFolder: () => void
  onClose: () => void
}

/** Toggle which virtual folders manually include `entry`, showing when a folder's pattern rule already matches it. */
export function AssignVirtualFoldersDialog({
  entry,
  entryTitle,
  folders,
  onNewFolder,
  onClose,
}: AssignVirtualFoldersDialogProps) {
  const queryClient = useQueryClient()
  const [busyId, setBusyId] = useState<string | null>(null)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const id = entryId(entry.key)

  const toggle = async (folder: ResolvedVirtualFolder, checked: boolean) => {
    setBusyId(folder.id)
    setError(null)
    try {
      const updated = await setVirtualFolderEntry(folder.id, entry.key, checked)
      queryClient.setQueryData<ResolvedVirtualFolder[]>(queryKeys.virtualFolders, (previous) =>
        previous?.map((item) => (item.id === updated.id ? updated : item)),
      )
      await queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
    } catch (failure) {
      setError(describeVirtualFolderError(failure))
    } finally {
      setBusyId(null)
    }
  }

  return (
    <Modal
      title={strings.virtualFolders.assignTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="secondary" onClick={onNewFolder}>
            {strings.virtualFolders.new}
          </Button>
          <Button variant="primary" onClick={onClose}>
            {strings.virtualFolders.done}
          </Button>
        </>
      }
    >
      <p className="text-xs text-fg-muted">{entryTitle}</p>
      {folders.length === 0 ? (
        <p className="text-sm text-fg-secondary">{strings.virtualFolders.assignEmpty}</p>
      ) : (
        <ul className="flex flex-col gap-2 text-sm">
          {folders.map((folder) => {
            const isManual = folder.manualEntries.some((key) => entryId(key) === id)
            const isRule = folder.ruleEntries.some((key) => entryId(key) === id)
            return (
              <li key={folder.id} className="flex items-center justify-between gap-3">
                <Checkbox
                  label={folder.name}
                  checked={isManual}
                  disabled={busyId === folder.id}
                  onChange={(checked) => void toggle(folder, checked)}
                />
                {isRule && (
                  <span className="shrink-0 rounded border border-line bg-input px-1.5 py-0.5 text-[11px] text-fg-muted">
                    {strings.virtualFolders.matchedByRule}
                  </span>
                )}
              </li>
            )
          })}
        </ul>
      )}
      {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
    </Modal>
  )
}
