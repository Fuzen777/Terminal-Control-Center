import type { Accent } from "./bindings/Accent"
import type { AppearanceSettings } from "./bindings/AppearanceSettings"
import type { ResolvedTheme } from "./bindings/ResolvedTheme"
import type { Theme } from "./bindings/Theme"
import { restyleTerminals } from "./terminals"

/** Resolves the theme shown on screen: explicit Light/Dark, else Windows' reported theme, else `prefers-color-scheme`. */
export function resolveTheme(
  theme: Theme | string | undefined,
  systemTheme: ResolvedTheme | string | undefined,
  windowsDark: boolean,
): ResolvedTheme {
  if (theme === "dark" || theme === "light") return theme
  if (systemTheme === "dark" || systemTheme === "light") return systemTheme
  return windowsDark ? "dark" : "light"
}

/**
 * Makes the UI light, dark, or follow Windows (Settings → Appearance): index.css sets `color-scheme` from
 * `data-theme` (and `data-system-theme` under Auto), so every light-dark() token, form control and scrollbar follows,
 * and the terminals take the palette of the theme now shown. The window's title bar and Mica follow through the app,
 * which sets the window's theme when the choice is saved, at startup, on OS switches, and when shown from the tray.
 */
export function applyTheme(theme: Theme) {
  document.documentElement.dataset.theme = theme
  restyleTerminals()
}

/** Locks `Theme::Auto` CSS and terminals to the resolved Windows theme reported by Rust so nothing lags behind DWM. */
export function applySystemTheme(theme: ResolvedTheme | null) {
  const root = document.documentElement
  if (theme === null) delete root.dataset.systemTheme
  else root.dataset.systemTheme = theme
  restyleTerminals()
}

/**
 * Colors primary buttons, focus rings, links and the favorite star with the accent picked in Settings → Appearance
 * (`data-accent`). The color picked for Custom is always set (`--accent-custom`), so its swatch shows it whichever
 * accent is on.
 */
export function applyAccent(accent: Accent, customAccent: string) {
  const root = document.documentElement
  root.dataset.accent = accent
  root.style.setProperty("--accent-custom", customAccent)
}

/** The theme and the accent, as Settings → Appearance has them. */
export function applyAppearance({ theme, accent, customAccent }: AppearanceSettings) {
  applyTheme(theme)
  applyAccent(accent, customAccent)
}
