import { useSyncExternalStore } from "react"
import type { Accent } from "./bindings/Accent"
import type { AppearanceSettings } from "./bindings/AppearanceSettings"
import type { Theme } from "./bindings/Theme"
import { restyleTerminals } from "./terminals"

/**
 * Makes the UI light, dark, or follow Windows (Settings → Appearance): index.css sets `color-scheme` from
 * `data-theme`, so every light-dark() token, form control and scrollbar follows, and the terminals take the palette of
 * the theme now shown. The window's title bar and Mica follow through the app, which sets the window's theme when the
 * choice is saved and at startup.
 */
export function applyTheme(theme: Theme) {
  document.documentElement.dataset.theme = theme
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

/** The theme a click on the title bar's theme button picks: the other one of light and dark from the theme shown (under
 * Auto, Windows' own). */
export function toggledTheme(theme: Theme, windowsDark: boolean): "light" | "dark" {
  const shownDark = theme === "auto" ? windowsDark : theme === "dark"
  return shownDark ? "light" : "dark"
}

const WINDOWS_DARK = "(prefers-color-scheme: dark)"

/** Whether Windows is in dark mode, kept current while it changes. The WebView's color scheme stays Windows' own
 * whatever theme is picked (AGENTS.md → Appearance), so this is what Auto shows. */
export function useWindowsDark(): boolean {
  return useSyncExternalStore(
    (changed) => {
      const query = window.matchMedia(WINDOWS_DARK)
      query.addEventListener("change", changed)
      return () => query.removeEventListener("change", changed)
    },
    () => window.matchMedia(WINDOWS_DARK).matches,
  )
}
