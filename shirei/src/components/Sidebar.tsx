import type { MouseEvent, ReactNode } from "react"
import type { LucideIcon } from "lucide-react"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

interface SidebarProps {
  /** What the sidebar lists, as screen readers name it. */
  label: string
  /** Its groups (`SidebarGroup`). */
  children?: ReactNode
  /** Its place in the window's grid. */
  className?: string
}

/** The column under the app's name: groups of items to jump to, scrolling when they don't fit. */
export function Sidebar({ label, children, className }: SidebarProps) {
  return (
    <nav aria-label={label} className={classes("flex min-h-0 flex-col gap-3 overflow-y-auto px-2 pb-3 *:shrink-0", className)}>
      {children}
    </nav>
  )
}

interface SidebarGroupProps {
  title: string
  /** Optional compact control at the right end of the section header (e.g. `+` to create a virtual folder). */
  action?: ReactNode
  children?: ReactNode
}

/** A titled group of the sidebar's items. */
export function SidebarGroup({ title, action, children }: SidebarGroupProps) {
  return (
    <section className="flex flex-col gap-0.5">
      <div className="flex items-center justify-between gap-1 px-3 pt-1 pb-0.5">
        <h2 className="min-w-0 truncate text-xs font-semibold text-fg-secondary">{title}</h2>
        {action}
      </div>
      {children && <ul className="flex flex-col gap-0.5">{children}</ul>}
    </section>
  )
}

interface SidebarItemProps {
  label: string
  icon?: LucideIcon
  /** Custom leading icon node (such as an `EntryIcon`) shown instead of `icon`. */
  leading?: ReactNode
  /** How many it holds, at its right end. */
  count?: number
  /** Whether it's the one shown. */
  current?: boolean
  /** How many levels in it sits, under the items above (a project under its category). */
  depth?: number
  /** Its hover text, when the label alone doesn't say enough. */
  hint?: string
  onSelect: () => void
  onContextMenu?: (event: MouseEvent) => void
}

/** One of the sidebar's items: a long label cut short, then how many it holds. A plain button rather than a `<Button>`,
 * since it's a full-width row (DESIGN.md → Buttons). */
export function SidebarItem({
  label,
  icon: Icon,
  leading,
  count,
  current = false,
  depth = 0,
  hint,
  onSelect,
  onContextMenu,
}: SidebarItemProps) {
  return (
    <li className="relative">
      {/* A dotted guide for each level it sits in, under where that level's labels start (its icon, for a root), so
          what belongs to what reads at a glance. Each reaches up over the gap above, joining the row's above it. */}
      {Array.from({ length: depth }, (_, level) => (
        <span
          key={level}
          aria-hidden
          style={{ left: 18 + level * 16 }}
          className="pointer-events-none absolute -top-0.5 bottom-0 border-l border-dotted border-line-strong"
        />
      ))}
      {/* The hint, or the label while it's cut short. */}
      <Tooltip label={hint ?? label} onlyWhenTruncated={hint === undefined} className="flex w-full">
      <button
        type="button"
        aria-current={current ? "location" : undefined}
        onClick={onSelect}
        onContextMenu={onContextMenu}
        // 12 px at the first level, then 16 px a level, so a nested label starts under its parent's.
        style={{ paddingLeft: 12 + depth * 16 }}
        className={classes(
          "flex h-7 w-full items-center gap-2 rounded-md pr-3 text-left text-[13px] transition-colors focus-visible:outline-2 focus-visible:outline-accent",
          current ? "font-medium text-fg" : "text-fg-muted hover:bg-input hover:text-fg",
        )}
      >
        {leading ?? (Icon && <Icon size={14} className="shrink-0" />)}
        <span className="min-w-0 flex-1 truncate">{label}</span>
        {count !== undefined && <span className="shrink-0 text-xs font-normal text-fg-muted tabular-nums">{count}</span>}
      </button>
      </Tooltip>
    </li>
  )
}
