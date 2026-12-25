import type { ITheme } from "@xterm/xterm"
import { resolveTheme } from "./theme"

/*
  The terminals' colors: Windows Terminal's One Half Dark and One Half Light, over a transparent background so the
  content layer (and Mica) shows through. These sixteen colors are the programs' palette, not the app's, which is why
  they live here and not as tokens in index.css.
*/

const TRANSPARENT = "#00000000"

const ONE_HALF_DARK: ITheme = {
  background: TRANSPARENT,
  foreground: "#dcdfe4",
  cursor: "#ffffff",
  cursorAccent: "#282c34",
  selectionBackground: "#ffffff40",
  black: "#282c34",
  red: "#e06c75",
  green: "#98c379",
  yellow: "#e5c07b",
  blue: "#61afef",
  magenta: "#c678dd",
  cyan: "#56b6c2",
  white: "#dcdfe4",
  brightBlack: "#5a6374",
  brightRed: "#e06c75",
  brightGreen: "#98c379",
  brightYellow: "#e5c07b",
  brightBlue: "#61afef",
  brightMagenta: "#c678dd",
  brightCyan: "#56b6c2",
  brightWhite: "#dcdfe4",
}

const ONE_HALF_LIGHT: ITheme = {
  background: TRANSPARENT,
  foreground: "#383a42",
  cursor: "#4f525d",
  cursorAccent: "#fafafa",
  selectionBackground: "#00000026",
  black: "#383a42",
  red: "#e45649",
  green: "#50a14f",
  yellow: "#c18301",
  blue: "#0184bc",
  magenta: "#a626a4",
  cyan: "#0997b3",
  white: "#fafafa",
  brightBlack: "#4f525d",
  brightRed: "#df6c75",
  brightGreen: "#98c379",
  brightYellow: "#e4c07a",
  brightBlue: "#61afef",
  brightMagenta: "#c577dd",
  brightCyan: "#56b5c1",
  brightWhite: "#ffffff",
}

/** Whether the window shows its dark theme: the one picked (`data-theme`), else Windows' (`data-system-theme` or media query). */
export function isDarkTheme(): boolean {
  const root = document.documentElement.dataset
  return resolveTheme(root.theme, root.systemTheme, window.matchMedia("(prefers-color-scheme: dark)").matches) === "dark"
}

/** The terminals' palette for the window's current theme. */
export function terminalTheme(): ITheme {
  return isDarkTheme() ? ONE_HALF_DARK : ONE_HALF_LIGHT
}
