import { createElement, useState } from "react"
import type { ProviderId } from "../bindings/ProviderId"
import type { ResolvedIcon } from "../bindings/ResolvedIcon"
import { iconColorClasses, iconImageUrl, iconTextClass, resolveLucideComponent } from "../icons"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

export type EntryIconSize = "xs" | "sm" | "md" | "lg"

const BOX_CLASSES: Record<EntryIconSize, string> = {
  xs: "size-4",
  sm: "size-7 rounded-md",
  md: "size-10 rounded-lg",
  lg: "size-12 rounded-xl",
}

const GLYPH_SIZES: Record<EntryIconSize, number> = {
  xs: 14,
  sm: 15,
  md: 20,
  lg: 24,
}

const EMOJI_CLASSES: Record<EntryIconSize, string> = {
  xs: "text-xs leading-none",
  sm: "text-sm leading-none",
  md: "text-xl leading-none",
  lg: "text-2xl leading-none",
}

const SUB_BADGE_BOX: Record<Exclude<EntryIconSize, "xs">, string> = {
  sm: "size-3.5 -right-1 -bottom-1 rounded",
  md: "size-5 -right-1 -bottom-1 rounded-md",
  lg: "size-5.5 -right-1 -bottom-1 rounded-md",
}

const SUB_BADGE_GLYPH: Record<Exclude<EntryIconSize, "xs">, number> = {
  sm: 9,
  md: 12,
  lg: 13,
}

interface EntryIconProps {
  icon: ResolvedIcon
  /** Optional bottom-right corner sub-badge (used in mixed views for project logo + action icon). */
  subBadge?: ResolvedIcon | null
  /** Fallback icon rendered when an image/asset fails to load. */
  fallbackIcon?: ResolvedIcon | null
  provider?: ProviderId
  size?: EntryIconSize
  /** Tooltip label (if empty, no tooltip wrapper is added). */
  tooltip?: string
  /** Optional click handler (turns the icon into an interactive button for opening the picker). */
  onClick?: () => void
  className?: string
}

/** Renders any `ResolvedIcon` (Lucide badge, emoji, or sandboxed `shirei-icon` image) with optional corner sub-badge
 * and graceful fallback if a file or cached asset goes missing. */
export function EntryIcon({
  icon,
  subBadge = null,
  fallbackIcon = null,
  provider,
  size = "sm",
  tooltip,
  onClick,
  className,
}: EntryIconProps) {
  const [failedUrl, setFailedUrl] = useState<string | null>(null)
  const rawUrl = iconImageUrl(icon.spec)
  const showFallback = rawUrl !== null && failedUrl === rawUrl
  const effective = showFallback ? (fallbackIcon ?? { ...icon, spec: { kind: "lucide", name: "wrench" }, source: "providerDefault" as const }) : icon
  const imageUrl = showFallback ? null : rawUrl

  const isBareSidebar = size === "xs"
  let content: React.ReactNode
  if (imageUrl !== null) {
    content = (
      <span className={classes("block shrink-0 overflow-hidden", BOX_CLASSES[size], isBareSidebar && "rounded")}>
        <img
          src={imageUrl}
          alt=""
          draggable={false}
          onError={() => setFailedUrl(imageUrl)}
          className="size-full object-contain"
        />
      </span>
    )
  } else if (effective.spec.kind === "emoji") {
    content = isBareSidebar ? (
      <span className={classes("flex shrink-0 items-center justify-center", BOX_CLASSES[size], EMOJI_CLASSES[size])}>
        {effective.spec.value}
      </span>
    ) : (
      <span
        className={classes(
          "flex shrink-0 items-center justify-center border",
          BOX_CLASSES[size],
          EMOJI_CLASSES[size],
          iconColorClasses(effective.color ?? "neutral"),
        )}
      >
        {effective.spec.value}
      </span>
    )
  } else {
    const glyph = createElement(resolveLucideComponent(effective, provider), { size: GLYPH_SIZES[size] })
    if (isBareSidebar) {
      content = (
        <span className={classes("flex shrink-0 items-center justify-center", BOX_CLASSES[size], iconTextClass(effective.color))}>
          {glyph}
        </span>
      )
    } else {
      const tinted = effective.color !== null
      content = (
        <span
          className={classes(
            "flex shrink-0 items-center justify-center border",
            BOX_CLASSES[size],
            tinted ? iconColorClasses(effective.color) : "border-line bg-input text-fg-muted",
          )}
        >
          {glyph}
        </span>
      )
    }
  }

  const badge =
    subBadge && size !== "xs" ? (
      <span
        aria-hidden
        className={classes(
          "absolute flex items-center justify-center overflow-hidden bg-bg shadow-sm",
          SUB_BADGE_BOX[size],
        )}
      >
        <span
          className={classes(
            "flex size-full items-center justify-center rounded-[inherit] border",
            subBadge.color !== null ? iconColorClasses(subBadge.color) : "border-line-strong bg-input text-fg-muted",
          )}
        >
          <SubBadgeGlyph icon={subBadge} provider={provider} size={SUB_BADGE_GLYPH[size]} />
        </span>
      </span>
    ) : null

  const inner = badge ? (
    <span className={classes("relative inline-flex shrink-0", className)}>
      {content}
      {badge}
    </span>
  ) : (
    <span className={classes("inline-flex shrink-0", className)}>{content}</span>
  )

  const element = onClick ? (
    <button
      type="button"
      onClick={(event) => {
        event.stopPropagation()
        onClick()
      }}
      onDoubleClick={(event) => event.stopPropagation()}
      aria-label={tooltip}
      className={classes(
        "inline-flex shrink-0 rounded-lg transition-transform hover:scale-105 focus-visible:outline-2 focus-visible:outline-accent",
        badge && "relative",
        className,
      )}
    >
      {content}
      {badge}
    </button>
  ) : (
    inner
  )

  return tooltip ? <Tooltip label={tooltip}>{element}</Tooltip> : element
}

function SubBadgeGlyph({ icon, provider, size }: { icon: ResolvedIcon; provider?: ProviderId; size: number }) {
  if (icon.spec.kind === "emoji") {
    return <span className="text-[9px] leading-none">{icon.spec.value}</span>
  }
  return createElement(resolveLucideComponent(icon, provider), { size })
}
