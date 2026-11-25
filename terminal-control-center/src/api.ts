import { Channel, invoke, isTauri } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import { getCurrentWindow } from "@tauri-apps/api/window"
import type { AppInfo } from "./bindings/AppInfo"
import type { ButtonPlace } from "./bindings/ButtonPlace"
import type { MaximizeButtonState } from "./bindings/MaximizeButtonState"
import type { RunId } from "./bindings/RunId"
import type { RunInfo } from "./bindings/RunInfo"
import { strings } from "./strings"

/*
  The only place the UI calls the Rust side or any Tauri API. Types come from src/bindings, generated from the Rust core.
  Outside Tauri (the UI opened in a plain browser to check a layout), reads return stand-ins and actions do nothing,
  instead of everything failing.
*/

export const queryKeys = {
  appInfo: ["app-info"],
} as const

/** Sent by the app when the pointer comes onto the maximize button, presses it or leaves: a window of the app's lies
 * over the button (`title_bar.rs`), so the WebView doesn't see the pointer there. */
const MAXIMIZE_BUTTON_EVENT = "maximize-button"

/** What a browser shows in place of the app's answers. */
const BROWSER_APP_INFO: AppInfo = { version: "browser", hasMicaBackdrop: false, windowsBuild: 0 }

export function getAppInfo(): Promise<AppInfo> {
  if (!isTauri()) return Promise.resolve(BROWSER_APP_INFO)
  return invoke<AppInfo>("app_info")
}

/** The window starts hidden (tauri.conf.json); the UI shows it once its first frame is painted. */
export async function showMainWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().show()
}

/** The title bar's Minimize: the window has no frame of its own (`title_bar.rs`). */
export async function minimizeWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().minimize()
}

/** The title bar's Maximize, or Restore Down while the window is maximized. */
export async function toggleMaximizeWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().toggleMaximize()
}

/** The title bar's Close: as Windows' own, it asks to close, and the app hides the window to the tray instead. */
export async function closeWindow(): Promise<void> {
  if (!isTauri()) return
  await getCurrentWindow().close()
}

/** Calls `handler` with whether the window is maximized, now and whenever its size changes. Never in a browser. */
export function onWindowMaximizedChanged(handler: (maximized: boolean) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  const window = getCurrentWindow()
  const tell = () => void window.isMaximized().then(handler)
  tell()
  return window.onResized(tell)
}

/** Calls `handler` with whether the window is in front, now and whenever that changes. Never in a browser. */
export function onWindowFocusChanged(handler: (focused: boolean) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  const window = getCurrentWindow()
  void window.isFocused().then(handler)
  return window.onFocusChanged(({ payload }) => handler(payload))
}

/** Lays the app's window that answers for the maximize button, so that Windows shows its Snap Layouts there, over the
 * UI's button at `place`. */
export async function placeMaximizeButton(place: ButtonPlace): Promise<void> {
  if (!isTauri()) return
  await invoke("place_maximize_button", { place })
}

/** Calls `handler` when the pointer comes onto the maximize button, presses it or leaves. */
export function onMaximizeButtonState(handler: (state: MaximizeButtonState) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<MaximizeButtonState>(MAXIMIZE_BUTTON_EVENT, (event) => handler(event.payload))
}

/** Sent by the app with a run's `RunInfo` when it starts or ends. */
const RUN_CHANGED_EVENT = "run-changed"

/** Every run, oldest first: in progress, and finished until closed. */
export function listRuns(): Promise<RunInfo[]> {
  if (!isTauri()) return Promise.resolve([])
  return invoke<RunInfo[]>("list_runs")
}

/** Calls `handler` with a run's state when it starts or ends. */
export function onRunChanged(handler: (run: RunInfo) => void): Promise<UnlistenFn> {
  if (!isTauri()) return Promise.resolve(() => {})
  return listen<RunInfo>(RUN_CHANGED_EVENT, (event) => handler(event.payload))
}

/** Development only: runs `text` with `cmd` in the home folder, as if typed at its prompt. */
export function runCommandLine(text: string): Promise<RunInfo> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunInfo>("run_command_line", { text })
}

/** A terminal attached to a run, until `stop`: what arrives after that is dropped. */
export interface RunAttachment {
  stop: () => void
}

/**
 * Sends `onOutput` the run's output so far, in one call, then its output as it comes. The app sends raw bytes, which
 * arrive as an `ArrayBuffer`. Replaces the terminal attached to the run before.
 */
export async function attachRun(run: RunId, onOutput: (bytes: Uint8Array) => void): Promise<RunAttachment> {
  let attached = true
  if (!isTauri()) return { stop: () => {} }
  const channel = new Channel<ArrayBuffer>()
  channel.onmessage = (message) => {
    if (attached) onOutput(new Uint8Array(message))
  }
  await invoke("attach_run", { run, channel })
  return {
    stop: () => {
      attached = false
    },
  }
}

/** Stops sending a run's output; the app keeps it for the next attach. */
export async function detachRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("detach_run", { run })
}

/** Sends what was typed in a run's terminal to its program. */
export async function writeRun(run: RunId, text: string): Promise<void> {
  if (!isTauri()) return
  await invoke("write_run", { run, text })
}

/** Gives a run's pseudo-console its terminal's size, in character cells. */
export async function resizeRun(run: RunId, columns: number, rows: number): Promise<void> {
  if (!isTauri()) return
  await invoke("resize_run", { run, columns, rows })
}

/** Ends a run and everything it started. */
export async function stopRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("stop_run", { run })
}

/** Starts a finished run again, in its tab. */
export async function restartRun(run: RunId): Promise<RunInfo> {
  if (!isTauri()) return Promise.reject(new Error(strings.errors.needsApp))
  return invoke<RunInfo>("restart_run", { run })
}

/** Forgets a run, stopping it first if it still runs. */
export async function closeRun(run: RunId): Promise<void> {
  if (!isTauri()) return
  await invoke("close_run", { run })
}