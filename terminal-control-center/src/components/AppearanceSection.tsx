import { useState } from "react"
import { useQueryClient } from "@tanstack/react-query"
import { Check, Pipette } from "lucide-react"
import type { Accent } from "../bindings/Accent"
import type { AppInfo } from "../bindings/AppInfo"
import type { AppearanceSettings } from "../bindings/AppearanceSettings"
import type { Theme } from "../bindings/Theme"
import type { WindowBackdrop } from "../bindings/WindowBackdrop"
import { queryKeys } from "../api"
import { strings } from "../strings"
import { applyAccent, effectiveWindowBackdrop } from "../theme"
import { useAppearance } from "../useAppearance"
import { Card } from "./Card"
import { ColorPickerPopover } from "@fuzen/ui/react"
import { prefersReducedMotion } from "../motion"
import { Field } from "./Field"
import { Section } from "./Section"
import { SegmentedControl } from "./SegmentedControl"
import { StatusMessage } from "./StatusMessage"
import { Tooltip } from "./Tooltip"

const text = strings.appearance

const THEME_OPTIONS = [
  { value: "auto", label: text.themes.auto },
  { value: "light", label: text.themes.light },
  { value: "dark", label: text.themes.dark },
] as const satisfies readonly { value: Theme; label: string }[]

/** The preset accents, in the picker's order; Custom comes last. */
const PRESET_ACCENTS = ["blue", "indigo", "teal", "green", "amber", "rose", "purple"] as const satisfies readonly Accent[]

const SWATCH_CLASSES =
  "flex size-7 items-center justify-center rounded-full bg-accent-fill text-on-accent transition-transform hover:scale-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-40"
const SELECTED_SWATCH_CLASSES = "outline-2 outline-offset-2 outline-fg-secondary"

/** Settings → Appearance: theme, window backdrop, and accent color, each taken at once. */
export function AppearanceSection() {
  const appInfo = useQueryClient().getQueryData<AppInfo>(queryKeys.appInfo)
  const { options, save, error } = useAppearance()

  const supportsMica = appInfo?.supportsMicaBackdrop ?? true
  const supportsAcrylic = appInfo?.supportsAcrylicBackdrop ?? true
  const backdropOptions = [
    {
      value: "mica" as const,
      label: text.backdrops.mica,
      hint: supportsMica ? text.backdropOptionHints.mica : text.backdropOptionHints.micaUnavailable,
      disabled: !supportsMica,
    },
    {
      value: "acrylic" as const,
      label: text.backdrops.acrylic,
      hint: supportsAcrylic ? text.backdropOptionHints.acrylic : text.backdropOptionHints.acrylicUnavailable,
      disabled: !supportsAcrylic,
    },
    {
      value: "solid" as const,
      label: text.backdrops.solid,
      hint: text.backdropOptionHints.solid,
    },
  ] satisfies readonly { value: WindowBackdrop; label: string; hint: string; disabled?: boolean }[]

  const backdropHint = !supportsAcrylic
    ? text.backdropHintUnsupported
    : !supportsMica
      ? text.backdropHintNoMica
      : text.backdropHint

  return (
    <Section title={text.title}>
      <Card className="flex flex-col gap-4 p-4">
        <Field label={text.theme} hint={text.themeHint}>
          <div>
            <SegmentedControl
              label={text.theme}
              options={THEME_OPTIONS}
              value={options?.theme ?? "auto"}
              disabled={!options}
              onChange={(theme) => void save({ theme })}
            />
          </div>
        </Field>
        <Field label={text.backdrop} hint={backdropHint}>
          <div>
            <SegmentedControl
              label={text.backdrop}
              options={backdropOptions}
              value={effectiveWindowBackdrop(options?.backdrop ?? "solid", appInfo)}
              disabled={!options}
              onChange={(backdrop) => void save({ backdrop })}
            />
          </div>
        </Field>
        <Field label={text.accent} hint={text.accentHint}>
          <div role="radiogroup" aria-label={text.accent} className="flex flex-wrap gap-2">
            {PRESET_ACCENTS.map((accent) => {
              const selected = (options?.accent ?? "blue") === accent
              return (
                <Tooltip key={accent} label={text.accents[accent]}>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={selected}
                    aria-label={text.accents[accent]}
                    data-accent={accent}
                    disabled={!options}
                    onClick={() => {
                      if (!selected) void save({ accent })
                    }}
                    className={`${SWATCH_CLASSES} ${selected ? SELECTED_SWATCH_CLASSES : ""}`}
                  >
                    {selected && <Check size={14} aria-hidden />}
                  </button>
                </Tooltip>
              )
            })}
            <CustomAccentSwatch
              options={options}
              onSelect={() => void save({ accent: "custom" })}
              onCommit={(customAccent) => void save({ accent: "custom", customAccent })}
            />
          </div>
        </Field>
        {error && <StatusMessage tone="danger" message={error.message} detail={error.detail} />}
      </Card>
    </Section>
  )
}

/**
 * The last swatch: opens the in-app color picker popover. Dragging previews `--accent-custom` live and saves to
 * `settings.json` on release or valid hex commit.
 */
function CustomAccentSwatch({
  options,
  onSelect,
  onCommit,
}: {
  options: AppearanceSettings | undefined
  onSelect: () => void
  onCommit: (color: string) => void
}) {
  const selected = options?.accent === "custom"
  const [open, setOpen] = useState(false)
  const [anchor, setAnchor] = useState<HTMLButtonElement | null>(null)

  return (
    <>
      <Tooltip label={text.accents.custom}>
        <button
          ref={setAnchor}
          type="button"
          role="radio"
          aria-checked={selected}
          aria-label={text.accents.custom}
          aria-haspopup="dialog"
          aria-expanded={open}
          data-accent="custom"
          disabled={!options}
          onClick={() => {
            if (!options) return
            const opening = !open
            setOpen(opening)
            if (opening && !selected) onSelect()
          }}
          className={`${SWATCH_CLASSES} ${selected ? SELECTED_SWATCH_CLASSES : ""}`}
        >
          {selected ? <Check size={14} aria-hidden /> : <Pipette size={14} aria-hidden />}
        </button>
      </Tooltip>
      {open && options && anchor && (
        <ColorPickerPopover
          anchor={anchor}
          value={options.customAccent}
          previewSwatchProps={{ "data-accent": "custom", className: "bg-accent-fill" }}
          resetValue="#155dfc"
          reducedMotion={prefersReducedMotion()}
          manageTooltips={false}
          labels={text.customPicker}
          onPreview={(hex) => applyAccent("custom", hex)}
          onCommit={onCommit}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  )
}
