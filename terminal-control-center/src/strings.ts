/**
 * Every piece of UI text, in English, kept here so translations can come later. Never write UI text in a component.
 * Labels are Title Case; sentences (descriptions, messages) are sentence case. See the workspace DESIGN.md → Copy.
 */
export const strings = {
  appName: "Terminal Control Center",
  version: (version: string) => `Version ${version}`,
  errors: {
    unexpected: "Something went wrong.",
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
