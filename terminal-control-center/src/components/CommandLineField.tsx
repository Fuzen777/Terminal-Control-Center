import { useState } from "react"
import { strings } from "../strings"
import { TextInput } from "./Field"

interface CommandLineFieldProps {
  onRun: (text: string) => Promise<void>
}

/** Development builds only: a command line run with `cmd` on Enter, until entries can be run from the list. */
export function CommandLineField({ onRun }: CommandLineFieldProps) {
  const [text, setText] = useState("")
  const [error, setError] = useState<string | null>(null)

  const run = async () => {
    if (text.trim() === "") return
    try {
      await onRun(text)
      setError(null)
      setText("")
    } catch (failure) {
      setError(String(failure))
    }
  }

  return (
    <div className="flex shrink-0 flex-col gap-1 border-t border-line px-3 py-2">
      <TextInput
        aria-label={strings.commandLine.label}
        placeholder={strings.commandLine.placeholder}
        value={text}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") void run()
        }}
        className="font-mono"
      />
      {error && (
        <p role="alert" className="text-xs text-danger select-text">
          {error}
        </p>
      )}
    </div>
  )
}
