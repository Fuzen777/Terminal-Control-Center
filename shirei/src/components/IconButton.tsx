import type { ButtonHTMLAttributes, Ref } from "react"
import type { LucideIcon } from "lucide-react"
import { Button, type ButtonVariant } from "./Button"
import { Tooltip } from "./Tooltip"

interface IconButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children" | "title" | "aria-label"> {
  /** What the button does: its tooltip and, for screen readers, its name. */
  label: string
  /** Its keyboard shortcut, written `Ctrl+Shift+J`, shown in its tooltip and told to screen readers. */
  keys?: string
  icon: LucideIcon
  variant?: ButtonVariant
  loading?: boolean
  /** Fills the icon with its color: a star that is on. */
  filled?: boolean
  /** The button itself, for a caller that focuses it. */
  ref?: Ref<HTMLButtonElement>
}

/**
 * A button that shows only an icon, with its label as its tooltip and aria-label. The tooltip listens on a wrapper,
 * so a disabled button still says what it is.
 */
export function IconButton({ label, keys, icon: Icon, variant = "ghost", filled = false, ...rest }: IconButtonProps) {
  return (
    <Tooltip label={label} keys={keys}>
      <Button size="icon" variant={variant} aria-label={label} aria-keyshortcuts={keys?.replace("Ctrl", "Control")} {...rest}>
        <Icon size={16} fill={filled ? "currentColor" : "none"} />
      </Button>
    </Tooltip>
  )
}
