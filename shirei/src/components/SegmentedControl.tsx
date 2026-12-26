import type { LucideIcon } from "lucide-react"
import { Tooltip } from "./Tooltip"

interface SegmentedOption<Value extends string> {
  value: Value
  label: string
  /** Shown instead of the label, which becomes the option's tooltip and its name for screen readers. */
  icon?: LucideIcon
  /** What a worded option means, as its hover text. */
  hint?: string
  /** An option that can't be chosen yet. */
  disabled?: boolean
}

interface SegmentedControlProps<Value extends string> {
  /** What is being chosen, for screen readers. */
  label: string
  options: readonly SegmentedOption<Value>[]
  value: Value
  onChange: (value: Value) => void
  disabled?: boolean
}

/** A choice between a few options shown side by side, such as an update channel, as words or icons. */
export function SegmentedControl<Value extends string>({
  label,
  options,
  value,
  onChange,
  disabled = false,
}: SegmentedControlProps<Value>) {
  return (
    <div role="radiogroup" aria-label={label} className="inline-flex w-fit rounded-md border border-line bg-input p-0.5">
      {options.map((option) => {
        const selected = option.value === value
        const Icon = option.icon
        const button = (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={selected}
            aria-label={Icon ? option.label : undefined}
            disabled={disabled || option.disabled}
            onClick={() => {
              if (!selected) onChange(option.value)
            }}
            className={`h-6 rounded text-xs font-medium transition-colors focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40 ${
              Icon ? "inline-flex items-center px-2" : "px-3 whitespace-nowrap"
            } ${selected ? "bg-accent-fill text-on-accent" : "text-fg-secondary hover:text-fg"}`}
          >
            {Icon ? <Icon size={14} /> : option.label}
          </button>
        )
        // An icon names itself in its tooltip; a text option's tooltip says what it does, when there's more to say.
        const tooltip = Icon ? option.label : option.hint
        return tooltip ? (
          <Tooltip key={option.value} label={tooltip}>
            {button}
          </Tooltip>
        ) : (
          button
        )
      })}
    </div>
  )
}

interface ToggleButtonProps {
  label: string
  /** What it does, as its hover text. */
  hint?: string
  pressed: boolean
  onChange: (pressed: boolean) => void
  disabled?: boolean
}

/** One choice that is on or off (such as Show Hidden), tinted subtly with the active accent when on. */
export function ToggleButton({ label, hint, pressed, onChange, disabled = false }: ToggleButtonProps) {
  const button = (
    <button
      type="button"
      aria-pressed={pressed}
      disabled={disabled}
      onClick={() => onChange(!pressed)}
      className={`h-7 rounded-md border px-2.5 text-xs font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40 ${
        pressed
          ? "border-accent-tint-border bg-accent-tint text-accent hover:bg-accent-tint-hover"
          : "border-line bg-input text-fg-secondary hover:bg-input-hover hover:text-fg"
      }`}
    >
      {label}
    </button>
  )
  return hint ? <Tooltip label={hint}>{button}</Tooltip> : button
}
