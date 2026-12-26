import { Terminal } from "@xterm/xterm"
import { FitAddon } from "@xterm/addon-fit"
import { SearchAddon } from "@xterm/addon-search"
import { WebglAddon } from "@xterm/addon-webgl"
import "@xterm/xterm/css/xterm.css"
import { attachRun, detachRun, openExternalUrl, resizeRun, writeRun } from "./api"
import type { RunId } from "./bindings/RunId"
import { belongsToApp } from "./shortcuts"
import { strings } from "./strings"
import { findWebLinksOnLine, parseSafeExternalUrl } from "./terminalLinks"
import { terminalTheme } from "./terminalTheme"

/*
  The runs' terminals, kept outside React: a terminal is made once per run and moved between containers, never made
  again on a re-render, so its screen and scrollback survive. Each is attached to its run while the window is visible:
  attaching resets it, then the app sends everything the run wrote so far, then its output as it comes.
*/

const FONT_SIZE = 13
const SCROLLBACK_LINES = 10_000
/** How long the terminal's size settles before the pseudo-console is told, while a panel is dragged. */
const RESIZE_DELAY_MS = 50
const LINK_TOOLTIP_EDGE_PX = 8
const LINK_TOOLTIP_GAP_PX = 10
const LINK_TOOLTIP_BELOW_OFFSET_PX = 16

/** Windows' virtual keys, which Ctrl shortcuts are matched by (AGENTS.md → Rules). */
const KEY_C = 67
const KEY_V = 86

interface RunTerminal {
  terminal: Terminal
  fit: FitAddon
  search: SearchAddon
  element: HTMLDivElement
  /** Whether `terminal.open` has run: it needs the element in the page. */
  opened: boolean
  /** Whether output is coming to it now. */
  attached: boolean
  /** Raised on each attach and detach, so output from an earlier attach that arrives late is dropped. */
  attachment: number
  /** The size the pseudo-console was last given. */
  columns: number
  rows: number
  resizeTimer: number | undefined
  cleanupLinks: (() => void) | undefined
  mountLinks: () => void
}

interface LinkTooltipController {
  mount: (container: HTMLElement, terminal: Terminal) => () => void
  show: (event: MouseEvent, url: string) => void
  hide: () => void
}

function createLinkTooltip(): LinkTooltipController {
  const box = document.createElement("div")
  box.setAttribute("aria-hidden", "true")
  box.className =
    "xterm-hover pointer-events-none fixed z-50 hidden max-w-md animate-tooltip-in rounded-lg bg-tooltip px-2 py-1 text-xs break-words text-on-tooltip shadow-md [overflow-wrap:anywhere]"

  const heading = document.createElement("div")
  heading.className = "font-medium"
  heading.textContent = strings.runs.openLink

  const target = document.createElement("div")
  target.className = "font-mono text-on-tooltip-soft"

  const hint = document.createElement("div")
  hint.className = "text-on-tooltip-soft"
  hint.textContent = strings.runs.clickToOpen

  box.append(heading, target, hint)

  const hide = () => {
    box.classList.add("hidden")
  }

  const show = (event: MouseEvent, url: string) => {
    if (!box.isConnected) return
    target.textContent = url
    box.style.visibility = "hidden"
    box.classList.remove("hidden")
    const rect = box.getBoundingClientRect()
    let top = event.clientY - rect.height - LINK_TOOLTIP_GAP_PX
    if (top < LINK_TOOLTIP_EDGE_PX) {
      top = Math.min(
        event.clientY + LINK_TOOLTIP_BELOW_OFFSET_PX,
        window.innerHeight - rect.height - LINK_TOOLTIP_EDGE_PX,
      )
    }
    top = Math.max(LINK_TOOLTIP_EDGE_PX, top)
    const left = Math.min(
      Math.max(event.clientX, LINK_TOOLTIP_EDGE_PX),
      Math.max(LINK_TOOLTIP_EDGE_PX, window.innerWidth - rect.width - LINK_TOOLTIP_EDGE_PX),
    )
    box.style.left = `${left}px`
    box.style.top = `${top}px`
    box.style.visibility = "visible"
  }

  const mount = (container: HTMLElement, terminal: Terminal) => {
    container.append(box)
    const scrollSubscription = terminal.onScroll(hide)
    container.addEventListener("mousedown", hide)
    return () => {
      hide()
      scrollSubscription.dispose()
      container.removeEventListener("mousedown", hide)
      box.remove()
    }
  }

  return { mount, show, hide }
}

function activateLink(terminal: Terminal, event: MouseEvent, rawUrl: string, hideTooltip: () => void) {
  if (event.button !== 0 || terminal.hasSelection()) return
  const safeUrl = parseSafeExternalUrl(rawUrl)
  if (safeUrl === null) return
  hideTooltip()
  void openExternalUrl(safeUrl).catch(() => {})
}

/** Windows' build number, for xterm.js to read the pseudo-console's output right (from `app_info`). */
let windowsBuild = 0
const runTerminals = new Map<RunId, RunTerminal>()
// Development only: the terminals, for scripts that drive the app to check it (AGENTS.md → Building and Testing).
if (import.meta.env.DEV) Object.assign(window, { shireiTerminals: runTerminals })

/** Called once at startup, before any terminal is made. */
export function configureTerminals(build: number) {
  windowsBuild = build
  // Detached while the window is hidden, so the app gathers output rather than sending it to a page that isn't
  // drawn; attached again, with everything kept meanwhile, when it shows.
  document.addEventListener("visibilitychange", () => {
    for (const [run, entry] of runTerminals) {
      if (document.hidden) detach(run, entry)
      else if (entry.opened) void attach(run, entry)
    }
  })
  // Under Auto, Windows switching between light and dark restyles them too.
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", restyleTerminals)
}

/** Gives every terminal the palette of the theme now shown, after the theme changed. */
export function restyleTerminals() {
  const theme = terminalTheme()
  for (const { terminal } of runTerminals.values()) terminal.options.theme = theme
}

function monospaceFont(): string {
  return getComputedStyle(document.documentElement).getPropertyValue("--font-mono").trim() || "monospace"
}

function create(run: RunId): RunTerminal {
  const element = document.createElement("div")
  element.className = "h-full w-full"
  const tooltip = createLinkTooltip()
  const terminal = new Terminal({
    fontFamily: monospaceFont(),
    fontSize: FONT_SIZE,
    scrollback: SCROLLBACK_LINES,
    allowTransparency: true,
    theme: terminalTheme(),
    windowsPty: { backend: "conpty", buildNumber: windowsBuild },
    linkHandler: {
      // Allow non-HTTP OSC 8 schemes to reach our validator so mailto: works while unsafe schemes remain blocked.
      allowNonHttpProtocols: true,
      activate: (event, text) => activateLink(terminal, event, text, tooltip.hide),
      hover: (event, text) => {
        const safeUrl = parseSafeExternalUrl(text)
        if (safeUrl !== null) tooltip.show(event, safeUrl)
        else tooltip.hide()
      },
      leave: () => tooltip.hide(),
    },
  })
  const fit = new FitAddon()
  const search = new SearchAddon()
  terminal.loadAddon(fit)
  terminal.loadAddon(search)
  const linkProviderDisposable = terminal.registerLinkProvider({
    provideLinks: (bufferLineNumber, callback) => {
      const detected = findWebLinksOnLine(terminal.buffer.active, bufferLineNumber, terminal.cols)
      if (detected.length === 0) {
        callback(undefined)
        return
      }
      callback(
        detected.map((link) => ({
          range: link.range,
          text: link.text,
          decorations: { underline: true, pointerCursor: true },
          activate: (event, text) => activateLink(terminal, event, text, tooltip.hide),
          hover: (event, text) => {
            const safeUrl = parseSafeExternalUrl(text)
            if (safeUrl !== null) tooltip.show(event, safeUrl)
            else tooltip.hide()
          },
          leave: () => tooltip.hide(),
          dispose: () => tooltip.hide(),
        })),
      )
    },
  })
  terminal.onData((text) => void writeRun(run, text))
  terminal.attachCustomKeyEventHandler((event) => keepsKey(event, terminal))
  const entry: RunTerminal = {
    terminal,
    fit,
    search,
    element,
    opened: false,
    attached: false,
    attachment: 0,
    columns: 0,
    rows: 0,
    resizeTimer: undefined,
    cleanupLinks: undefined,
    mountLinks: () => {
      const container = terminal.element
      if (!container) return
      const unmountTooltip = tooltip.mount(container, terminal)
      entry.cleanupLinks = () => {
        linkProviderDisposable.dispose()
        unmountTooltip()
      }
    },
  }
  runTerminals.set(run, entry)
  return entry
}

/**
 * Whether xterm.js handles a key itself. The app's own chords (Ctrl+Tab, Ctrl+Shift and a key) go on to the window's
 * shortcuts. Ctrl+C with text selected and Ctrl+V are left to the WebView, whose copy and paste xterm.js then handles;
 * Ctrl+C without a selection reaches the program and interrupts it.
 */
function keepsKey(event: KeyboardEvent, terminal: Terminal): boolean {
  if (belongsToApp(event)) return false
  if (event.type !== "keydown") return true
  const ctrlAlone = event.ctrlKey && !event.shiftKey && !event.altKey && !event.metaKey
  if (!ctrlAlone) return true
  if (event.keyCode === KEY_C) return !terminal.hasSelection()
  return event.keyCode !== KEY_V
}

/** The renderer drawn on the GPU, dropped for xterm.js's own if the GPU context is ever lost. */
function drawOnGpu(terminal: Terminal) {
  try {
    const webgl = new WebglAddon()
    webgl.onContextLoss(() => webgl.dispose())
    terminal.loadAddon(webgl)
  } catch {
    // No WebGL: xterm.js's own renderer stays.
  }
}

async function attach(run: RunId, entry: RunTerminal) {
  const attachment = ++entry.attachment
  entry.attached = true
  entry.terminal.reset()
  await attachRun(run, (bytes) => {
    if (entry.attachment === attachment) entry.terminal.write(bytes)
  })
  sendSize(run, entry)
}

function detach(run: RunId, entry: RunTerminal) {
  if (!entry.attached) return
  entry.attachment++
  entry.attached = false
  void detachRun(run)
}

/** Shows the run's terminal in `host`, hiding the others there, and attaches it if it isn't. */
export function showTerminal(run: RunId, host: HTMLElement) {
  const entry = runTerminals.get(run) ?? create(run)
  for (const child of host.children) (child as HTMLElement).hidden = child !== entry.element
  if (entry.element.parentElement !== host) host.append(entry.element)
  entry.element.hidden = false
  if (!entry.opened) {
    entry.terminal.open(entry.element)
    entry.mountLinks()
    drawOnGpu(entry.terminal)
    entry.opened = true
  }
  fitNow(run, entry)
  if (!entry.attached && !document.hidden) void attach(run, entry)
  entry.terminal.focus()
}

/** Fits the run's terminal to its container after it changed size, and tells the pseudo-console once it settles. */
export function fitTerminal(run: RunId) {
  const entry = runTerminals.get(run)
  if (!entry) return
  window.clearTimeout(entry.resizeTimer)
  entry.resizeTimer = window.setTimeout(() => fitNow(run, entry), RESIZE_DELAY_MS)
}

function fitNow(run: RunId, entry: RunTerminal) {
  // A hidden or collapsed container has no size to fit to.
  if (!entry.opened || entry.element.offsetWidth === 0 || entry.element.offsetHeight === 0) return
  entry.fit.fit()
  sendSize(run, entry)
}

function sendSize(run: RunId, entry: RunTerminal) {
  const { cols, rows } = entry.terminal
  if (cols === entry.columns && rows === entry.rows) return
  entry.columns = cols
  entry.rows = rows
  void resizeRun(run, cols, rows)
}

/** Attaches the run's terminal again from a clean screen, for a run started again in its tab. */
export function reattachTerminal(run: RunId) {
  const entry = runTerminals.get(run)
  if (!entry?.opened) return
  // The size is sent again, as a Rerun starts at the last size the app was told.
  entry.columns = 0
  void attach(run, entry)
}

/** Forgets the run's terminal, for a closed run. */
export function disposeTerminal(run: RunId) {
  const entry = runTerminals.get(run)
  if (!entry) return
  window.clearTimeout(entry.resizeTimer)
  entry.cleanupLinks?.()
  entry.cleanupLinks = undefined
  entry.terminal.dispose()
  entry.element.remove()
  runTerminals.delete(run)
}

/**
 * Selects the next match of `text` in the run's output, after the current one (`forward`) or before it, going round;
 * `incremental` keeps the current match while it still matches, as the text is typed. False when nothing matches.
 */
export function findInTerminal(run: RunId, text: string, forward: boolean, incremental = false): boolean {
  const entry = runTerminals.get(run)
  if (!entry || text === "") return false
  return forward ? entry.search.findNext(text, { incremental }) : entry.search.findPrevious(text)
}

/** Ends a find: the match is no longer selected. */
export function endTerminalFind(run: RunId) {
  runTerminals.get(run)?.terminal.clearSelection()
}

/** Puts the keyboard in the run's terminal. */
export function focusTerminal(run: RunId) {
  runTerminals.get(run)?.terminal.focus()
}
