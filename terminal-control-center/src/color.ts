/** An HSV color: hue in [0, 360], saturation and value in [0, 1]. */
export interface HsvColor {
  h: number
  s: number
  v: number
}

const DEFAULT_HEX = "#155dfc"

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

/** Accepts optional leading `#` followed by 6 hex digits; returns lowercase `#rrggbb` or null. */
export function parseHexColor(input: string): string | null {
  const trimmed = input.trim()
  const digits = trimmed.startsWith("#") ? trimmed.slice(1) : trimmed
  if (!/^[0-9a-fA-F]{6}$/.test(digits)) return null
  return `#${digits.toLowerCase()}`
}

/** Converts `#rrggbb` (falling back to the default accent blue) into HSV. */
export function hexToHsv(hex: string): HsvColor {
  const normalized = parseHexColor(hex) ?? DEFAULT_HEX
  const r = parseInt(normalized.slice(1, 3), 16) / 255
  const g = parseInt(normalized.slice(3, 5), 16) / 255
  const b = parseInt(normalized.slice(5, 7), 16) / 255
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const delta = max - min

  let h = 0
  if (delta !== 0) {
    if (max === r) h = 60 * (((g - b) / delta) % 6)
    else if (max === g) h = 60 * ((b - r) / delta + 2)
    else h = 60 * ((r - g) / delta + 4)
  }
  if (h < 0) h += 360
  const s = max === 0 ? 0 : delta / max
  return { h, s, v: max }
}

/** Converts clamped HSV back to lowercase `#rrggbb`. */
export function hsvToHex({ h, s, v }: HsvColor): string {
  const hue = ((h % 360) + 360) % 360
  const sat = clamp(s, 0, 1)
  const val = clamp(v, 0, 1)
  const c = val * sat
  const x = c * (1 - Math.abs(((hue / 60) % 2) - 1))
  const m = val - c

  let r1 = 0
  let g1 = 0
  let b1 = 0
  if (hue < 60) {
    r1 = c
    g1 = x
  } else if (hue < 120) {
    r1 = x
    g1 = c
  } else if (hue < 180) {
    g1 = c
    b1 = x
  } else if (hue < 240) {
    g1 = x
    b1 = c
  } else if (hue < 300) {
    r1 = x
    b1 = c
  } else {
    r1 = c
    b1 = x
  }

  const toHex = (channel: number) =>
    Math.round(clamp(channel + m, 0, 1) * 255)
      .toString(16)
      .padStart(2, "0")
  return `#${toHex(r1)}${toHex(g1)}${toHex(b1)}`
}
