import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react"
import { createPortal } from "react-dom"
import { hexToHsv, hsvToHex, parseHexColor, type HsvColor } from "../color"
import { strings } from "../strings"
import { TextInput } from "./Field"

/** Margin kept from the window's edges, in pixels. */
const EDGE = 8
/** Gap between the anchor swatch and the popover. */
const GAP = 8

interface ColorPickerPopoverProps {
  anchor: HTMLElement
  value: string
  onPreview: (hex: string) => void
  onCommit: (hex: string) => void
  onClose: () => void
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

/**
 * In-app custom accent picker anchored to the Custom swatch in Settings → Appearance: a 2D saturation/brightness
 * square, a hue slider, and a `#rrggbb` hex field. Dragging previews live and saves on release.
 */
export function ColorPickerPopover({ anchor, value, onPreview, onCommit, onClose }: ColorPickerPopoverProps) {
  const panelRef = useRef<HTMLDivElement>(null)
  const [place, setPlace] = useState<{ left: number; top: number }>({ left: 0, top: 0 })
  const [placed, setPlaced] = useState(false)
  const [hsv, setHsv] = useState<HsvColor>(() => hexToHsv(value))
  const [hexDraft, setHexDraft] = useState(() => parseHexColor(value) ?? value.toLowerCase())
  const draggingSv = useRef(false)
  const draggingHue = useRef(false)

  // Keep local HSV/hex synced if `value` changes externally (e.g. failed save reverting), without resetting hue on drags.
  const [syncedValue, setSyncedValue] = useState(value)
  if (syncedValue !== value) {
    setSyncedValue(value)
    const normalized = parseHexColor(value)
    if (normalized && normalized !== hsvToHex(hsv)) {
      setHsv(hexToHsv(normalized))
      setHexDraft(normalized)
    }
  }

  useLayoutEffect(() => {
    const position = () => {
      const panel = panelRef.current
      if (!panel) return
      const anchorRect = anchor.getBoundingClientRect()
      const panelRect = panel.getBoundingClientRect()
      const fitsBelow = anchorRect.bottom + GAP + panelRect.height + EDGE <= window.innerHeight
      const wantedTop = fitsBelow ? anchorRect.bottom + GAP : anchorRect.top - GAP - panelRect.height
      const wantedLeft = anchorRect.left
      setPlace({
        left: clamp(wantedLeft, EDGE, Math.max(EDGE, window.innerWidth - panelRect.width - EDGE)),
        top: clamp(wantedTop, EDGE, Math.max(EDGE, window.innerHeight - panelRect.height - EDGE)),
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
  }, [anchor])

  useEffect(() => {
    const closeOnOutsideClick = (event: MouseEvent) => {
      const target = event.target as Node
      if (panelRef.current?.contains(target) || anchor.contains(target)) return
      onClose()
    }
    const closeOnEscape = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape") return
      event.preventDefault()
      event.stopPropagation()
      onClose()
    }
    document.addEventListener("mousedown", closeOnOutsideClick)
    document.addEventListener("keydown", closeOnEscape, true)
    return () => {
      document.removeEventListener("mousedown", closeOnOutsideClick)
      document.removeEventListener("keydown", closeOnEscape, true)
    }
  }, [anchor, onClose])

  const applyHsv = (next: HsvColor, commit: boolean) => {
    const hex = hsvToHex(next)
    setHsv(next)
    setHexDraft(hex)
    onPreview(hex)
    if (commit) onCommit(hex)
  }

  const svFromPointer = (element: HTMLDivElement, clientX: number, clientY: number): HsvColor => {
    const rect = element.getBoundingClientRect()
    const s = clamp((clientX - rect.left) / rect.width, 0, 1)
    const v = clamp(1 - (clientY - rect.top) / rect.height, 0, 1)
    return { ...hsv, s, v }
  }

  const hueFromPointer = (element: HTMLDivElement, clientX: number): HsvColor => {
    const rect = element.getBoundingClientRect()
    const h = clamp((clientX - rect.left) / rect.width, 0, 1) * 360
    return { ...hsv, h }
  }

  const onSvPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    event.preventDefault()
    draggingSv.current = true
    event.currentTarget.setPointerCapture(event.pointerId)
    applyHsv(svFromPointer(event.currentTarget, event.clientX, event.clientY), false)
  }

  const onSvPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingSv.current) return
    applyHsv(svFromPointer(event.currentTarget, event.clientX, event.clientY), false)
  }

  const onSvPointerEnd = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingSv.current) return
    draggingSv.current = false
    const next = svFromPointer(event.currentTarget, event.clientX, event.clientY)
    applyHsv(next, true)
  }

  const onHuePointerDown = (event: PointerEvent<HTMLDivElement>) => {
    event.preventDefault()
    draggingHue.current = true
    event.currentTarget.setPointerCapture(event.pointerId)
    applyHsv(hueFromPointer(event.currentTarget, event.clientX), false)
  }

  const onHuePointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingHue.current) return
    applyHsv(hueFromPointer(event.currentTarget, event.clientX), false)
  }

  const onHuePointerEnd = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingHue.current) return
    draggingHue.current = false
    const next = hueFromPointer(event.currentTarget, event.clientX)
    applyHsv(next, true)
  }

  const onSvKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? 0.1 : 0.02
    let next: HsvColor | null = null
    if (event.key === "ArrowLeft") next = { ...hsv, s: clamp(hsv.s - step, 0, 1) }
    else if (event.key === "ArrowRight") next = { ...hsv, s: clamp(hsv.s + step, 0, 1) }
    else if (event.key === "ArrowDown") next = { ...hsv, v: clamp(hsv.v - step, 0, 1) }
    else if (event.key === "ArrowUp") next = { ...hsv, v: clamp(hsv.v + step, 0, 1) }
    if (!next) return
    event.preventDefault()
    event.stopPropagation()
    applyHsv(next, true)
  }

  const onHueKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? 15 : 2
    let next: HsvColor | null = null
    if (event.key === "ArrowLeft") next = { ...hsv, h: clamp(hsv.h - step, 0, 360) }
    else if (event.key === "ArrowRight") next = { ...hsv, h: clamp(hsv.h + step, 0, 360) }
    if (!next) return
    event.preventDefault()
    event.stopPropagation()
    applyHsv(next, true)
  }

  const commitHex = () => {
    const parsed = parseHexColor(hexDraft)
    if (!parsed) {
      setHexDraft(hsvToHex(hsv))
      return
    }
    setHsv(hexToHsv(parsed))
    setHexDraft(parsed)
    onPreview(parsed)
    if (parsed !== parseHexColor(value)) onCommit(parsed)
  }

  const text = strings.appearance.customPicker
  return createPortal(
    <div
      ref={panelRef}
      role="dialog"
      aria-label={text.label}
      style={{ left: place.left, top: place.top, visibility: placed ? "visible" : "hidden" }}
      className="fixed z-50 flex flex-col gap-3 rounded-lg border border-line-strong bg-bg p-3 shadow-lg"
    >
      <div
        role="slider"
        tabIndex={0}
        aria-label={text.saturationBrightness}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(hsv.s * 100)}
        aria-valuetext={`${Math.round(hsv.s * 100)}%, ${Math.round(hsv.v * 100)}%`}
        style={{ "--picker-hue": hsv.h } as CSSProperties}
        onPointerDown={onSvPointerDown}
        onPointerMove={onSvPointerMove}
        onPointerUp={onSvPointerEnd}
        onPointerCancel={onSvPointerEnd}
        onKeyDown={onSvKeyDown}
        className="color-picker-sv relative h-36 w-52 cursor-crosshair touch-none rounded-md border border-line select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
      >
        <div
          aria-hidden
          style={{ left: `${hsv.s * 100}%`, top: `${(1 - hsv.v) * 100}%` }}
          className="pointer-events-none absolute size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-on-accent shadow-sm ring-1 ring-backdrop"
        />
      </div>
      <div
        role="slider"
        tabIndex={0}
        aria-label={text.hue}
        aria-valuemin={0}
        aria-valuemax={360}
        aria-valuenow={Math.round(hsv.h)}
        onPointerDown={onHuePointerDown}
        onPointerMove={onHuePointerMove}
        onPointerUp={onHuePointerEnd}
        onPointerCancel={onHuePointerEnd}
        onKeyDown={onHueKeyDown}
        className="color-picker-hue relative h-3 w-52 cursor-ew-resize touch-none rounded-full border border-line select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
      >
        <div
          aria-hidden
          style={{ left: `${(hsv.h / 360) * 100}%` }}
          className="pointer-events-none absolute top-1/2 size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-on-accent bg-bg shadow-sm ring-1 ring-backdrop"
        />
      </div>
      <div className="flex items-center gap-2">
        <span
          aria-hidden
          data-accent="custom"
          className="size-7 shrink-0 rounded-full border border-line bg-accent-fill"
        />
        <TextInput
          aria-label={text.hex}
          value={hexDraft}
          maxLength={7}
          onChange={(event) => {
            const next = event.target.value
            setHexDraft(next)
            const parsed = parseHexColor(next)
            if (parsed) {
              setHsv(hexToHsv(parsed))
              onPreview(parsed)
            }
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault()
              commitHex()
            } else if (event.key === "Escape") {
              event.preventDefault()
              event.stopPropagation()
              onClose()
            }
          }}
          onBlur={commitHex}
          className="h-7 min-w-0 flex-1 font-mono text-xs"
        />
      </div>
    </div>,
    document.body,
  )
}
