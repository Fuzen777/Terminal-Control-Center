import { useMemo, useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import { FolderOpen, ImagePlus, Search } from "lucide-react"
import type { FolderIcon } from "../bindings/FolderIcon"
import type { IconColor } from "../bindings/IconColor"
import type { IconSpec } from "../bindings/IconSpec"
import type { ResolvedIcon } from "../bindings/ResolvedIcon"
import type { RootId } from "../bindings/RootId"
import {
  extractAppIcon,
  importIconImage,
  listCachedIcons,
  pickIconBinary,
  pickIconImage,
  queryKeys,
} from "../api"
import { describeIconError, type ErrorDescription } from "../errors"
import {
  CURATED_EMOJIS,
  ICON_COLORS,
  filterIconCatalog,
  formatIconSource,
  formatStoredIcon,
  iconColorClasses,
  iconImageUrl,
  iconSwatchClass,
} from "../icons"
import { strings } from "../strings"
import { Button } from "./Button"
import { TextInput } from "./Field"
import { Modal } from "./Modal"
import { StatusMessage } from "./StatusMessage"
import { classes } from "./styles"
import { Tooltip } from "./Tooltip"

type PickerTab = "lucide" | "emoji" | "image"

interface IconPickerModalProps {
  /** What is being customized (entry title, folder breadcrumb, or virtual folder name). */
  targetLabel: string
  /** Current explicit custom override (or null when using auto/inherited layers). */
  currentCustom: ResolvedIcon | null
  /** Currently displayed resolved icon (used to show the active provenance label). */
  currentResolved: ResolvedIcon | null
  /** Optional root id so in-root images stay portable and relative in `.shirei.toml`. */
  rootId: RootId | null
  /** All known folder icons so detected project logos appear in the quick-reuse strip. */
  folderIcons: readonly FolderIcon[]
  /** Saves a new custom icon (`icon = null` resets to auto). */
  onSave: (icon: string | null, color: IconColor | null) => Promise<void>
  onClose: () => void
}

/** Unified 3-tab icon picker modal: searchable Lucide icons + semantic color, Emoji + tint, and Image / App Icon. */
export function IconPickerModal({
  targetLabel,
  currentCustom,
  currentResolved,
  rootId,
  folderIcons,
  onSave,
  onClose,
}: IconPickerModalProps) {
  const queryClient = useQueryClient()
  const initialTab: PickerTab =
    currentCustom?.spec.kind === "emoji"
      ? "emoji"
      : currentCustom?.spec.kind === "file" || currentCustom?.spec.kind === "asset"
        ? "image"
        : "lucide"
  const [tab, setTab] = useState<PickerTab>(initialTab)
  const [search, setSearch] = useState("")
  const [selectedColor, setSelectedColor] = useState<IconColor>(currentCustom?.color ?? currentResolved?.color ?? "blue")
  const [emojiInput, setEmojiInput] = useState(currentCustom?.spec.kind === "emoji" ? currentCustom.spec.value : "")
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)

  const cachedAssetsQuery = useQuery({
    queryKey: queryKeys.cachedIcons,
    queryFn: listCachedIcons,
    staleTime: 10_000,
  })

  const filteredIcons = useMemo(() => filterIconCatalog(search), [search])

  // Deduplicated quick-reuse strip of cached assets plus detected project/desktop.ini logos.
  const reusableImages = useMemo<IconSpec[]>(() => {
    const seen = new Set<string>()
    const items: IconSpec[] = []
    const push = (spec: IconSpec) => {
      const key = `${spec.kind}:${spec.kind === "asset" ? spec.id : spec.kind === "file" ? `${spec.root}/${spec.path}` : ""}`
      if (seen.has(key)) return
      seen.add(key)
      items.push(spec)
    }
    for (const folder of folderIcons) {
      if (
        (folder.icon.source === "projectFile" ||
          folder.icon.source === "desktopIni" ||
          folder.icon.source === "custom") &&
        (folder.icon.spec.kind === "file" || folder.icon.spec.kind === "asset")
      ) {
        if (folder.icon.spec.kind === "asset" || (rootId !== null && folder.icon.spec.root === rootId)) {
          push(folder.icon.spec)
        }
      }
    }
    for (const assetId of cachedAssetsQuery.data ?? []) {
      push({ kind: "asset", id: assetId })
    }
    return items
  }, [folderIcons, cachedAssetsQuery.data, rootId])

  const commit = async (icon: string | null, color: IconColor | null, closeAfter = false) => {
    setBusy(true)
    setError(null)
    try {
      await onSave(icon, color)
      if (closeAfter) onClose()
    } catch (failure) {
      setError(describeIconError(failure))
    } finally {
      setBusy(false)
    }
  }

  const pickAndImportImage = async () => {
    const chosen = await pickIconImage(strings.icons.browseImageTitle)
    if (!chosen) return
    setBusy(true)
    setError(null)
    try {
      const spec = await importIconImage(chosen, rootId)
      if (spec.kind === "asset") {
        void queryClient.invalidateQueries({ queryKey: queryKeys.cachedIcons })
      }
      await onSave(formatStoredIcon(spec), null)
    } catch (failure) {
      setError(describeIconError(failure))
    } finally {
      setBusy(false)
    }
  }

  const pickAndExtractBinary = async () => {
    const chosen = await pickIconBinary(strings.icons.extractAppTitle)
    if (!chosen) return
    setBusy(true)
    setError(null)
    try {
      const spec = await extractAppIcon(chosen, 0)
      void queryClient.invalidateQueries({ queryKey: queryKeys.cachedIcons })
      await onSave(formatStoredIcon(spec), null)
    } catch (failure) {
      setError(describeIconError(failure))
    } finally {
      setBusy(false)
    }
  }

  const selectColor = (color: IconColor) => {
    setSelectedColor(color)
    if (currentCustom && (currentCustom.spec.kind === "lucide" || currentCustom.spec.kind === "emoji")) {
      void commit(formatStoredIcon(currentCustom.spec), color)
    }
  }

  return (
    <Modal
      title={strings.icons.title}
      onClose={onClose}
      actions={
        <div className="flex w-full items-center justify-between gap-2">
          <Button variant="ghost" disabled={busy || currentCustom === null} onClick={() => void commit(null, null)}>
            {strings.icons.resetToAuto}
          </Button>
          <Button variant="primary" onClick={onClose}>
            {strings.icons.done}
          </Button>
        </div>
      }
    >
      <div className="flex flex-col gap-3 text-xs">
        <div className="min-w-0">
          <p className="truncate text-fg-secondary">{targetLabel}</p>
          <p className="mt-0.5 text-accent">{formatIconSource(currentCustom ?? currentResolved)}</p>
        </div>

        <div role="tablist" className="flex gap-1 border-b border-line pb-2">
          {(["lucide", "emoji", "image"] as const).map((key) => (
            <button
              key={key}
              type="button"
              role="tab"
              aria-selected={tab === key}
              onClick={() => setTab(key)}
              className={classes(
                "rounded-md px-2.5 py-1 text-xs font-medium transition-colors focus-visible:outline-2 focus-visible:outline-accent",
                tab === key ? "bg-accent-fill text-on-accent" : "text-fg-secondary hover:bg-input hover:text-fg",
              )}
            >
              {strings.icons.tabs[key]}
            </button>
          ))}
        </div>

        {tab !== "image" && (
          <div className="flex items-center justify-between gap-2">
            <span className="text-fg-muted">{strings.icons.badgeColor}</span>
            <div role="radiogroup" aria-label={strings.icons.badgeColor} className="flex items-center gap-1.5">
              {ICON_COLORS.map((color) => {
                const active = selectedColor === color
                return (
                  <Tooltip key={color} label={strings.icons.colors[color]}>
                    <button
                      type="button"
                      role="radio"
                      aria-checked={active}
                      aria-label={strings.icons.colors[color]}
                      onClick={() => selectColor(color)}
                      className={classes(
                        "size-5 rounded-full transition-transform focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
                        iconSwatchClass(color),
                        active ? "scale-110 ring-2 ring-fg ring-offset-2 ring-offset-bg" : "opacity-80 hover:opacity-100",
                      )}
                    />
                  </Tooltip>
                )
              })}
            </div>
          </div>
        )}

        {tab === "lucide" && (
          <div className="flex flex-col gap-2.5">
            <div className="relative">
              <Search size={14} className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-fg-muted" />
              <TextInput
                type="search"
                aria-label={strings.icons.searchPlaceholder}
                placeholder={strings.icons.searchPlaceholder}
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                className="h-8 w-full pl-8 text-xs"
              />
            </div>
            {filteredIcons.length === 0 ? (
              <p className="py-6 text-center text-fg-muted">{strings.icons.noMatches}</p>
            ) : (
              <div className="grid max-h-56 grid-cols-6 gap-1.5 overflow-y-auto pr-1 [scrollbar-gutter:stable]">
                {filteredIcons.map((item) => {
                  const Icon = item.icon
                  const selected = currentCustom?.spec.kind === "lucide" && currentCustom.spec.name === item.name
                  return (
                    <Tooltip key={item.name} label={item.label}>
                      <button
                        type="button"
                        disabled={busy}
                        aria-label={item.label}
                        aria-pressed={selected}
                        onClick={() => void commit(`lucide:${item.name}`, selectedColor)}
                        className={classes(
                          "flex h-10 w-full items-center justify-center rounded-lg border transition-colors focus-visible:outline-2 focus-visible:outline-accent",
                          selected
                            ? iconColorClasses(selectedColor)
                            : "border-line bg-input text-fg-secondary hover:bg-input-hover hover:text-fg",
                        )}
                      >
                        <Icon size={18} />
                      </button>
                    </Tooltip>
                  )
                })}
              </div>
            )}
          </div>
        )}

        {tab === "emoji" && (
          <div className="flex flex-col gap-3">
            <div className="flex items-center gap-2">
              <TextInput
                aria-label={strings.icons.customEmoji}
                placeholder={strings.icons.customEmojiPlaceholder}
                value={emojiInput}
                onChange={(event) => setEmojiInput(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter" && emojiInput.trim() !== "") {
                    event.preventDefault()
                    void commit(`emoji:${emojiInput.trim()}`, selectedColor)
                  }
                }}
                className="h-8 flex-1 text-xs"
              />
              <Button
                variant="secondary"
                size="sm"
                disabled={busy || emojiInput.trim() === ""}
                onClick={() => void commit(`emoji:${emojiInput.trim()}`, selectedColor)}
              >
                {strings.icons.useEmoji}
              </Button>
            </div>
            <div className="grid grid-cols-6 gap-1.5">
              {CURATED_EMOJIS.map((emoji) => {
                const selected = currentCustom?.spec.kind === "emoji" && currentCustom.spec.value === emoji
                return (
                  <button
                    key={emoji}
                    type="button"
                    disabled={busy}
                    aria-pressed={selected}
                    onClick={() => {
                      setEmojiInput(emoji)
                      void commit(`emoji:${emoji}`, selectedColor)
                    }}
                    className={classes(
                      "flex h-10 items-center justify-center rounded-lg border text-xl leading-none transition-colors focus-visible:outline-2 focus-visible:outline-accent",
                      selected
                        ? iconColorClasses(selectedColor)
                        : "border-line bg-input hover:bg-input-hover",
                    )}
                  >
                    {emoji}
                  </button>
                )
              })}
            </div>
          </div>
        )}

        {tab === "image" && (
          <div className="flex flex-col gap-3">
            <div className="flex flex-wrap gap-2">
              <Button variant="secondary" size="sm" loading={busy} onClick={() => void pickAndImportImage()}>
                <ImagePlus size={14} className="shrink-0 text-fg-secondary" />
                {strings.icons.browseImage}
              </Button>
              <Button variant="secondary" size="sm" loading={busy} onClick={() => void pickAndExtractBinary()}>
                <FolderOpen size={14} className="shrink-0 text-fg-secondary" />
                {strings.icons.extractApp}
              </Button>
            </div>
            <div className="flex flex-col gap-1.5">
              <span className="text-fg-muted">{strings.icons.detectedAndCached}</span>
              {reusableImages.length === 0 ? (
                <p className="rounded-lg border border-line bg-input px-3 py-4 text-center text-fg-muted">
                  {strings.icons.noDetectedImages}
                </p>
              ) : (
                <div className="grid max-h-44 grid-cols-5 gap-2 overflow-y-auto pr-1 [scrollbar-gutter:stable]">
                  {reusableImages.map((spec) => {
                    const url = iconImageUrl(spec)
                    if (!url) return null
                    const stored = formatStoredIcon(spec)
                    const selected =
                      currentCustom !== null && formatStoredIcon(currentCustom.spec) === stored
                    return (
                      <button
                        key={stored}
                        type="button"
                        disabled={busy}
                        aria-pressed={selected}
                        onClick={() => void commit(stored, null)}
                        className={classes(
                          "flex h-12 items-center justify-center overflow-hidden rounded-lg border p-1.5 transition-colors focus-visible:outline-2 focus-visible:outline-accent",
                          selected
                            ? "border-accent-tint-border bg-accent-tint"
                            : "border-line bg-input hover:bg-input-hover",
                        )}
                      >
                        <img src={url} alt="" draggable={false} className="size-8 object-contain" />
                      </button>
                    )
                  })}
                </div>
              )}
            </div>
          </div>
        )}

        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </div>
    </Modal>
  )
}
