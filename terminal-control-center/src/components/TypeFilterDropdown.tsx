import { useEffect, useLayoutEffect, useRef, useState } from "react"
import { createPortal } from "react-dom"
import { Check, ChevronDown, ListFilter, Minus, X } from "lucide-react"
import type { ProviderId } from "../bindings/ProviderId"
import { providerIcons, providerLabel, providerOrder } from "../providers"
import { strings } from "../strings"
import {
  activeTypeFilterCount,
  EMPTY_TYPE_FILTERS,
  flipTypeFilter,
  isTypeFiltered,
  removeTypeFilter,
  soloTypeFilter,
  toggleTypeFilter,
  type TypeFilters,
} from "../typeFilters"
import { Tooltip } from "./Tooltip"

/** Gap kept between the trigger button and the dropdown panel, in pixels. */
const GAP = 4
/** Margin kept from the viewport's edges, in pixels. */
const EDGE = 8

export interface TypeOption {
  type: ProviderId
  count: number
}

interface TypeFilterDropdownProps {
  options: readonly TypeOption[]
  totalCount: number
  filters: TypeFilters
  onChange: (next: TypeFilters) => void
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

function summaryText(filters: TypeFilters): string {
  const included = filters.include.length
  const excluded = filters.exclude.length
  const text = strings.entries.typeFilters
  if (included === 0 && excluded === 0) return text.allTypes
  if (excluded === 0) return text.selectedCount(included)
  if (included === 0) return text.excludedCount(excluded)
  return text.selectedAndExcluded(included, excluded)
}

/**
 * Compact **Types** multi-select filter trigger and portaled checklist popover.
 * Left-click toggles include/off (or clears exclude), right-click on a row solos that type, and right-click on the
 * trigger clears all active type filters without changing the popover's open state.
 */
export function TypeFilterDropdown({ options, totalCount, filters, onChange }: TypeFilterDropdownProps) {
  const [open, setOpen] = useState(false)
  const triggerRef = useRef<HTMLButtonElement>(null)
  const panelRef = useRef<HTMLDivElement>(null)
  const [place, setPlace] = useState<{ left: number; top: number; maxHeight: number }>({
    left: 0,
    top: 0,
    maxHeight: 360,
  })
  const [placed, setPlaced] = useState(false)

  const filtered = isTypeFiltered(filters)
  const count = activeTypeFilterCount(filters)
  const text = strings.entries.typeFilters

  useLayoutEffect(() => {
    if (!open) return
    const position = () => {
      const trigger = triggerRef.current
      const panel = panelRef.current
      if (!trigger || !panel) return
      const anchorRect = trigger.getBoundingClientRect()
      const panelWidth = panel.offsetWidth
      const desiredHeight = Math.min(panel.scrollHeight, 360)
      const roomBelow = window.innerHeight - anchorRect.bottom - GAP - EDGE
      const roomAbove = anchorRect.top - GAP - EDGE
      const openAbove = roomBelow < Math.min(desiredHeight, 180) && roomAbove > roomBelow
      const maxHeight = Math.max(120, openAbove ? roomAbove : roomBelow)
      const renderedHeight = Math.min(desiredHeight, maxHeight)
      const wantedTop = openAbove ? anchorRect.top - GAP - renderedHeight : anchorRect.bottom + GAP
      setPlace({
        left: clamp(anchorRect.left, EDGE, Math.max(EDGE, window.innerWidth - panelWidth - EDGE)),
        top: clamp(wantedTop, EDGE, Math.max(EDGE, window.innerHeight - renderedHeight - EDGE)),
        maxHeight,
      })
      setPlaced(true)
    }
    position()
    window.addEventListener("resize", position)
    window.addEventListener("scroll", position, true)
    return () => {
      window.removeEventListener("resize", position)
      window.removeEventListener("scroll", position, true)
    }
  }, [open, options.length])

  useEffect(() => {
    if (!open) return
    const closeOnOutsideClick = (event: MouseEvent) => {
      const target = event.target as Node
      if (panelRef.current?.contains(target) || triggerRef.current?.contains(target)) return
      setOpen(false)
      setPlaced(false)
    }
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return
      event.preventDefault()
      event.stopPropagation()
      setOpen(false)
      setPlaced(false)
      triggerRef.current?.focus()
    }
    document.addEventListener("mousedown", closeOnOutsideClick)
    document.addEventListener("keydown", closeOnEscape, true)
    return () => {
      document.removeEventListener("mousedown", closeOnOutsideClick)
      document.removeEventListener("keydown", closeOnEscape, true)
    }
  }, [open])

  const triggerButton = (
    <button
      ref={triggerRef}
      type="button"
      aria-haspopup="dialog"
      aria-expanded={open}
      onClick={() => {
        if (open) {
          setOpen(false)
          setPlaced(false)
        } else {
          setOpen(true)
        }
      }}
      onContextMenu={(event) => {
        event.preventDefault()
        if (filtered) onChange(EMPTY_TYPE_FILTERS)
      }}
      className={`inline-flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-accent ${
        filtered
          ? "border-accent-tint-border bg-accent-tint text-accent hover:bg-accent-tint-hover"
          : "border-line bg-input text-fg-secondary hover:bg-input-hover hover:text-fg"
      }`}
    >
      <ListFilter size={13} aria-hidden />
      <span>{strings.entries.types}</span>
      {filtered && (
        <span className="rounded bg-accent-tint-hover px-1 text-[11px] leading-tight tabular-nums">{count}</span>
      )}
      <ChevronDown size={13} aria-hidden className={open ? "rotate-180 transition-transform" : "transition-transform"} />
    </button>
  )

  return (
    <>
      <Tooltip label={filtered ? text.triggerClearHint : text.triggerHint}>{triggerButton}</Tooltip>
      {open &&
        createPortal(
          <div
            ref={panelRef}
            role="dialog"
            aria-label={strings.entries.types}
            style={{
              left: place.left,
              top: place.top,
              maxHeight: place.maxHeight,
              visibility: placed ? "visible" : "hidden",
            }}
            className="fixed z-50 flex min-w-56 flex-col overflow-hidden rounded-lg border border-line-strong bg-bg shadow-lg"
          >
            <div className="border-b border-line py-1">
              <button
                type="button"
                onClick={() => onChange(EMPTY_TYPE_FILTERS)}
                className="flex w-full items-center gap-2.5 px-3 py-1.5 text-left text-xs transition-colors hover:bg-input"
              >
                <span
                  className={`flex size-3.5 shrink-0 items-center justify-center rounded border ${
                    !filtered
                      ? "border-accent-fill bg-accent-fill text-on-accent"
                      : "border-line-strong bg-transparent"
                  }`}
                >
                  {!filtered && <Check size={10} aria-hidden />}
                </span>
                <span className={`flex-1 truncate ${!filtered ? "font-medium text-fg" : "text-fg-secondary"}`}>
                  {text.all}
                </span>
                <span className="shrink-0 text-xs text-fg-muted tabular-nums">{totalCount}</span>
              </button>
            </div>
            <div className="min-h-0 flex-1 overflow-y-auto py-1">
              {options.map(({ type, count: entryCount }) => {
                const Icon = providerIcons[type]
                const included = filters.include.includes(type)
                const excluded = filters.exclude.includes(type)
                const dimmed = entryCount === 0 && !included && !excluded
                return (
                  <button
                    key={type}
                    type="button"
                    onClick={() => onChange(toggleTypeFilter(filters, type))}
                    onContextMenu={(event) => {
                      event.preventDefault()
                      onChange(soloTypeFilter(filters, type))
                    }}
                    className={`flex w-full items-center gap-2.5 px-3 py-1.5 text-left text-xs transition-colors hover:bg-input ${
                      dimmed ? "opacity-50" : ""
                    }`}
                  >
                    <span
                      className={`flex size-3.5 shrink-0 items-center justify-center rounded border ${
                        included
                          ? "border-accent-fill bg-accent-fill text-on-accent"
                          : excluded
                            ? "border-dashed border-fg-muted bg-transparent text-fg-muted"
                            : "border-line-strong bg-transparent"
                      }`}
                    >
                      {included && <Check size={10} aria-hidden />}
                      {excluded && <Minus size={10} aria-hidden />}
                    </span>
                    <Icon size={14} aria-hidden className={included ? "shrink-0 text-fg" : "shrink-0 text-fg-muted"} />
                    <span
                      className={`flex-1 truncate ${
                        included
                          ? "font-medium text-fg"
                          : excluded
                            ? "text-fg-muted line-through"
                            : "text-fg-secondary"
                      }`}
                    >
                      {providerLabel(type)}
                    </span>
                    <span className="shrink-0 text-xs text-fg-muted tabular-nums">{entryCount}</span>
                  </button>
                )
              })}
            </div>
            <div className="flex items-center justify-between gap-3 border-t border-line px-3 py-1.5 text-xs text-fg-muted">
              <span>{summaryText(filters)}</span>
              <button
                type="button"
                disabled={!filtered}
                onClick={() => onChange(EMPTY_TYPE_FILTERS)}
                className="font-medium text-fg-secondary transition-colors hover:text-fg disabled:cursor-not-allowed disabled:opacity-40"
              >
                {text.clear}
              </button>
            </div>
          </div>,
          document.body,
        )}
    </>
  )
}

interface ActiveTypeChipsProps {
  filters: TypeFilters
  onChange: (next: TypeFilters) => void
}

/** Inline active include/exclude filter chips shown beside the **Types** button when filtered. */
export function ActiveTypeChips({ filters, onChange }: ActiveTypeChipsProps) {
  if (!isTypeFiltered(filters)) return null
  const included = providerOrder.filter((type) => filters.include.includes(type))
  const excluded = providerOrder.filter((type) => filters.exclude.includes(type))
  const chips = [
    ...included.map((type) => ({ type, direction: "include" as const })),
    ...excluded.map((type) => ({ type, direction: "exclude" as const })),
  ]
  const text = strings.entries.typeFilters

  return (
    <>
      {chips.map(({ type, direction }) => {
        const Icon = providerIcons[type]
        const label = providerLabel(type)
        const isExclude = direction === "exclude"
        return (
          <Tooltip key={`${direction}-${type}`} label={text.chipHint}>
            <span
              onMouseDown={(event) => {
                if (event.button !== 1) return
                event.preventDefault()
                onChange(removeTypeFilter(filters, type))
              }}
              onContextMenu={(event) => {
                event.preventDefault()
                onChange(flipTypeFilter(filters, type))
              }}
              className={`inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border px-2 text-xs transition-colors ${
                isExclude
                  ? "border-dashed border-fg-muted bg-transparent text-fg-muted hover:bg-input"
                  : "border-accent-tint-border bg-accent-tint text-accent hover:bg-accent-tint-hover"
              }`}
            >
              <Icon size={12} aria-hidden className="shrink-0" />
              <span className={isExclude ? "line-through" : undefined}>{label}</span>
              <button
                type="button"
                aria-label={text.removeFilter(label)}
                onClick={(event) => {
                  event.stopPropagation()
                  onChange(removeTypeFilter(filters, type))
                }}
                className="flex items-center rounded-sm opacity-75 transition-opacity hover:opacity-100 focus-visible:outline-2 focus-visible:outline-accent"
              >
                <X size={11} aria-hidden />
              </button>
            </span>
          </Tooltip>
        )
      })}
    </>
  )
}
