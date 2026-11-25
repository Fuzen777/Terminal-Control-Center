/**
 * Every piece of UI text, in English, kept here so translations can come later. Never write UI text in a component.
 * Labels are Title Case; sentences (descriptions, messages) are sentence case. See the workspace DESIGN.md → Copy.
 */
export const strings = {
  appName: "Terminal Control Center",
  version: (version: string) => `Version ${version}`,
  errors: {
    unexpected: "Something went wrong.",
    /** In a plain browser, where the UI is only looked at. */
    needsApp: "Runs need the app.",
  },
  runs: {
    /** The panel of run tabs, as screen readers name it. */
    panel: "Runs",
    stop: "Stop",
    rerun: "Rerun",
    close: "Close",
    collapse: "Collapse",
    expand: "Expand",
    maximize: "Maximize",
    restore: "Restore",
    /** The line between the list and the panel, which drags to resize it. */
    resize: "Resize",
    running: "Running",
    succeeded: "Succeeded",
    failed: (exitCode: number | null) => (exitCode === null ? "Failed" : `Failed with Exit Code ${exitCode}`),
    stopped: "Stopped",
  },
  /** Development builds only: the field above the terminal panel. */
  commandLine: {
    label: "Command Line",
    placeholder: "Run with cmd…",
  },
  window: {
    minimize: "Minimize",
    maximize: "Maximize",
    restore: "Restore Down",
    close: "Close",
  },
  nav: {
    /** The sidebar, as screen readers name it. */
    sidebar: "Entries",
    /** The views' tabs, as screen readers name them. */
    views: "Views",
  },
  shortcuts: {
    /** A control's hover text with its shortcut: "Settings (Ctrl+,)". */
    withKeys: (label: string, keys: string) => `${label} (${keys})`,
  },
  undoToast: {
    undo: "Undo",
    dismiss: "Dismiss",
  },
  details: {
    /** The panel along the bottom of the content layer that shows the selected entry, as screen readers name it. */
    label: "Details",
  },
  /** The content layer before any folder is added. */
  noRoots: {
    title: "No Folders Yet",
    body: "Folders you add are searched for scripts and tasks, which then show here.",
  },
}
