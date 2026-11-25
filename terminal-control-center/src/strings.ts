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
  /** When something happened, as the list and the details say it. */
  time: {
    justNow: "Just now",
    minutesAgo: (minutes: number) => `${minutes} min ago`,
    hoursAgo: (hours: number) => `${hours} h ago`,
    daysAgo: (days: number) => (days === 1 ? "Yesterday" : `${days} days ago`),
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
    path: "Path",
    commandLine: "Command Line",
    arguments: "Arguments",
    argumentsPlaceholder: "None",
    argumentsHint: "Split as Windows splits a command line. Run and Enter use them.",
    lastRuns: "Last Runs",
    neverRun: "Never run yet.",
    /** A past run's arguments, after its time. */
    withArguments: (text: string) => `with ${text}`,
  },
  /** The content layer before any folder is added. */
  noRoots: {
    title: "No Folders Yet",
    body: "Folders you add are searched for scripts and tasks, which then show here.",
  },
  /** The sidebar's places and the list's titles. */
  places: {
    all: "All Entries",
    favorites: "Favorites",
    running: "Running",
    recent: "Recent",
    folders: "Folders",
    library: "Library",
    settings: "Settings",
    searchResults: "Search Results",
    /** Between the folders of an entry's place and its name: "Apps › Tsundoku › Check". */
    separator: " › ",
  },
  entries: {
    /** The list of entries, as screen readers name it. */
    list: "Entries",
    search: "Search",
    searchPlaceholder: "Search Entries…",
    /** The type filters, as screen readers name them. */
    types: "Types",
    showType: (type: string) => `Show ${type}`,
    rescan: "Scan Folders Again",
    scanning: {
      title: "Scanning Folders",
      body: "Scripts and tasks show here once the scan ends.",
    },
    empty: {
      title: "No Entries Found",
      body: "No script or task was found in this folder.",
    },
    noMatches: {
      title: "No Matches",
      body: "No entry matches the search or the type filters.",
      clear: "Clear Filters",
    },
    noFavorites: {
      title: "No Favorites Yet",
      body: "Entries marked as favorites show here.",
    },
    nothingRunning: {
      title: "Nothing Running",
      body: "Entries in progress show here.",
    },
    noRecent: {
      title: "No Recent Runs",
      body: "Entries run lately show here.",
    },
    sort: "Sort",
    sorts: {
      recent: "Recent",
      mostUsed: "Most Used",
      name: "Name",
    },
    sortHints: {
      recent: "Latest run first",
      mostUsed: "Most runs first",
      name: "In alphabetical order",
    },
    /** A row's last run, in its hover text: "Succeeded, 3 min ago". */
    lastRun: (outcome: string, when: string) => `${outcome}, ${when}`,
    runCount: (count: number) => (count === 1 ? "Run once" : `Run ${count} times`),
  },
  /** What can be done to an entry: its row's buttons and menu, and the details. */
  entry: {
    menu: "Entry Actions",
    run: "Run",
    runAnother: "Run Another",
    showRun: "Show Run",
    openInEditor: "Open in Editor",
    revealInFolder: "Reveal in Folder",
    copyCommand: "Copy Command",
    copyPath: "Copy Path",
    commandCopied: "Command copied",
    pathCopied: "Path copied",
    errors: {
      unknownEntry: "This entry is no longer there. Scan the folders again.",
      unsafeName: (name: string, character: string) =>
        `cmd misreads the ${character} in ${name}. Rename it without ${character} to run it.`,
      notStarted: "Couldn't start the run.",
      notOpened: "Couldn't open it.",
      notCopied: "Couldn't copy to the clipboard.",
    },
  },
  /** The script types, as Settings → Sources and the type filters name them. Brand names keep their own case. */
  providers: {
    powerShell: "PowerShell",
    batch: "Batch",
    registry: "Registry",
    vbScript: "VBScript",
    autoHotkey: "AutoHotkey",
    bash: "Bash",
    python: "Python",
    npm: "npm",
    cargo: "Cargo",
    dotNet: ".NET",
    custom: "Custom",
  },
  roots: {
    title: "Roots",
    addFolder: "Add Folder…",
    /** The folder dialog's title. */
    pickFolder: "Add a Folder",
    name: "Name",
    enabled: "Enabled",
    projectDepth: "Project Depth",
    projectDepthHint: "How many folder levels under the root name a project.",
    remove: "Remove",
    confirmRemove: "Confirm",
    none: "No folder added yet.",
    errors: {
      notAFolder: "This folder can't be found. Pick another one.",
      alreadyAdded: (root: string) => `This folder is already added, as ${root}.`,
      insideRoot: (root: string) => `This folder is inside ${root}, which is already added. Its scripts already show.`,
      holdsRoot: (root: string) => `This folder holds ${root}, which is already added. Remove ${root} first to add it.`,
      unknownRoot: "This folder was already removed.",
      notSaved: "Couldn't save the settings. Try again.",
    },
  },
}
