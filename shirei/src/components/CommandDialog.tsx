import { useId, useState, type FormEvent } from "react"
import { useQueryClient } from "@tanstack/react-query"
import type { CommandDraft } from "../bindings/CommandDraft"
import type { RootId } from "../bindings/RootId"
import { queryKeys, saveCommand } from "../api"
import { describeConfigError, type ErrorDescription } from "../errors"
import { strings } from "../strings"
import { Button } from "./Button"
import { Field, TextInput } from "./Field"
import { Modal } from "./Modal"
import { StatusMessage } from "./StatusMessage"

/** A custom command to write: a new one, with its folder filled in, or one to edit, with its name before. */
export interface CommandToEdit {
  root: RootId
  /** Its name before the edit; null for a new command. */
  original: string | null
  draft: CommandDraft
}

interface CommandDialogProps {
  command: CommandToEdit
  onClose: () => void
}

/** New Command… and Edit Command…: Name, Command, Folder and Description, saved in the root's config. */
export function CommandDialog({ command, onClose }: CommandDialogProps) {
  const queryClient = useQueryClient()
  const [draft, setDraft] = useState(command.draft)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const formId = useId()
  const ids = { name: useId(), run: useId(), folder: useId(), description: useId() }

  const save = async (event: FormEvent) => {
    event.preventDefault()
    setSaving(true)
    setError(null)
    try {
      await saveCommand(command.root, command.original, draft)
      await queryClient.invalidateQueries({ queryKey: queryKeys.entries })
      onClose()
    } catch (failure) {
      setError(describeConfigError(failure))
    } finally {
      setSaving(false)
    }
  }

  const field = (key: keyof CommandDraft) => ({
    id: ids[key],
    value: draft[key],
    onChange: (event: { target: { value: string } }) => setDraft({ ...draft, [key]: event.target.value }),
  })

  return (
    <Modal
      title={command.original === null ? strings.commands.newTitle : strings.commands.editTitle}
      onClose={onClose}
      actions={
        <>
          <Button variant="ghost" onClick={onClose}>
            {strings.commands.cancel}
          </Button>
          <Button variant="primary" type="submit" form={formId} loading={saving}>
            {strings.commands.save}
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={(event) => void save(event)} className="flex flex-col gap-4 text-sm">
        <Field label={strings.commands.name} htmlFor={ids.name}>
          <TextInput {...field("name")} />
        </Field>
        <Field label={strings.commands.command} hint={strings.commands.commandHint} htmlFor={ids.run}>
          <TextInput {...field("run")} className="font-mono" />
        </Field>
        <Field label={strings.commands.folder} hint={strings.commands.folderHint} htmlFor={ids.folder}>
          <TextInput {...field("folder")} placeholder={strings.commands.folderPlaceholder} className="font-mono" />
        </Field>
        <Field label={strings.commands.description} htmlFor={ids.description}>
          <TextInput {...field("description")} />
        </Field>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </form>
    </Modal>
  )
}
