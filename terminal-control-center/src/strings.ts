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
    closeRunning: {
      title: "Stop and Close Tab?",
      body: (title: string) => `${title} is still running. Closing its tab stops it.`,
      cancel: "Cancel",
      confirm: "Stop and Close",
    },
    alreadyRunning: {
      title: "Already Running",
      body: (title: string) => `${title} is already running in a terminal tab.`,
      confirmWarning: "This entry asks for confirmation before running.",
      remember: "Remember as Default",
      cancel: "Cancel",
      focusExisting: "Focus Existing Tab",
      stopAndRestart: "Stop & Restart",
      runInNewTab: "Run in New Tab",
    },
    collapse: "Collapse",
    expand: "Expand",
    maximize: "Maximize",
    restore: "Restore",
    /** The line between the list and the panel, which drags to resize it. */
    resize: "Resize",
    /** Find in the shown run's output. */
    find: "Find in Output",
    findPlaceholder: "Find in Output…",
    noMatches: "No Matches",
    previousMatch: "Previous Match",
    nextMatch: "Next Match",
    closeFind: "Close Find",
    openLink: "Open Link",
    clickToOpen: "Click to open.",
    ongoingHint: "Ongoing — closes without confirmation.",
    running: "Running",
    succeeded: "Succeeded",
    failed: (exitCode: number | null) => (exitCode === null ? "Failed" : `Failed with Exit Code ${exitCode}`),
    stopped: "Stopped",
    /** A Detached run, which has no end the app hears of. */
    started: "Started",
    /** The toast after a Detached run starts. */
    startedEntry: (name: string) => `Started ${name}`,
    /** An Elevated run whose Windows prompt was declined. */
    cancelled: "Cancelled",
    /** The toast after an Elevated run opens in an administrator's window, when sudo doesn't run inline. */
    inWindow: (name: string) =>
      `${name} runs in an administrator's window, so its output isn't kept here. Set sudo to Inline to keep it.`,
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
  nav: {
    /** The sidebar, as screen readers name it. */
    sidebar: "Entries",
    /** The views' tabs, as screen readers name them. */
    views: "Views",
  },
  undoToast: {
    undo: "Undo",
    dismiss: "Dismiss",
  },
  details: {
    /** The full-height right-side details inspector, as screen readers name it. */
    label: "Details",
    collapse: "Hide Details",
    expand: "Show Details",
    resize: "Resize Details",
    empty: "Select an entry to inspect details.",
    path: "Path",
    commandLine: "Command Line",
    virtualFolders: "Virtual Folders",
    noVirtualFolders: "None",
    arguments: "Arguments",
    argumentsPlaceholder: "None",
    argumentsHint: "Split as Windows splits a command line. Run and Enter use them.",
    lastRuns: "Last Runs",
    neverRun: "Never run yet.",
    /** A past run's arguments, after its time. */
    withArguments: (text: string) => `with ${text}`,
  },
  /** Settings → Runs: what running an already-active entry does. */
  runsSettings: {
    title: "Runs",
    alreadyRunning: "When Already Running",
    alreadyRunningHint:
      "What Run does when an entry already has an active terminal tab. Registry files always focus their running tab.",
    actions: {
      ask: "Ask",
      focusExisting: "Focus Existing",
      stopAndRestart: "Stop & Restart",
      runInNewTab: "Run in New Tab",
    },
    notSaved: "Couldn't save the setting. Try again.",
  },
  /** The content layer before any folder is added. */
  background: {
    title: "Background",
    shortcut: "Shortcut",
    shortcutHint: "Shows the window from any app, with the search ready; pressed again, it hides it.",
    /** The shortcut field while it waits for keys. */
    pressKeys: "Press the Keys",
    /** The shortcut field with no shortcut. */
    noShortcut: "None",
    clearShortcut: "Clear",
    startWithWindows: "Start with Windows",
    startWithWindowsHint: "Starts in the tray when you sign in.",
    startWithWindowsDevelopment: "Only the installed app starts with Windows.",
    notSaved: "Couldn't save the setting.",
    /** Key names in a shortcut, joined by `+`. */
    keys: { ctrl: "Ctrl", alt: "Alt", shift: "Shift", win: "Win", space: "Space" },
    errors: {
      unsupportedKey: "That key can't be a shortcut. Use a letter, a digit, F1 to F12 or Space.",
      needsModifier: "Hold Ctrl, Alt or Win with that key, or it would stop typing it everywhere.",
      altGr: "Ctrl+Alt is AltGr on your layout. Pick another chord.",
      taken: "Another app already uses that shortcut. The previous one still works.",
      notSaved: "Couldn't save the shortcut.",
    },
  },
  /** The steps after the first folder is added. */
  setup: {
    shortcutTitle: "Pick a Shortcut",
    shortcutBody: "A shortcut brings this window up from any app, with the search ready.",
    startupTitle: "Start with Windows?",
    startupBody: "The app then waits in the tray from the moment you sign in.",
    startWithWindows: "Start with Windows",
    skip: "Skip",
  },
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
    virtualFolders: "Virtual Folders",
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
    typeFilters: {
      all: "All",
      clear: "Clear",
      allTypes: "All types",
      selectedCount: (count: number) => `${count} selected`,
      excludedCount: (count: number) => `${count} excluded`,
      selectedAndExcluded: (selected: number, excluded: number) => `${selected} selected · ${excluded} excluded`,
      triggerHint: "Filter by script type.",
      triggerClearHint: "Right-click to clear type filters.",
      chipHint: "Right-click to switch include or exclude. Middle-click to remove.",
      removeFilter: (type: string) => `Remove ${type} Filter`,
    },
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
      body: "Entries starred with Add to Favorites show here.",
    },
    showHidden: "Show Hidden",
    nothingRunning: {
      title: "Nothing Running",
      body: "Entries in progress show here.",
    },
    noRecent: {
      title: "No Recent Runs",
      body: "Entries run lately show here.",
    },
    emptyVirtualFolder: {
      title: "No Entries Yet",
      body: "Add entries from their right-click menu or Details panel, or edit this folder to add pattern rules.",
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
    addToFavorites: "Add to Favorites",
    removeFromFavorites: "Remove from Favorites",
    virtualFolders: "Virtual Folders…",
    removeFromVirtualFolder: (folder: string) => `Remove from ${folder}`,
    /** Run, pressed once on an entry that asks first. */
    confirmRun: "Confirm",
    /** A registry file's Run. */
    apply: "Apply",
    undoLastApply: "Undo Last Apply",
    /** Under the selected entry that asks first, after one Enter. */
    pressEnterAgain: "Press Enter again to run it.",
    hide: "Hide",
    showAgain: "Show Again",
    /** A hidden row's mark, beside its name. */
    hidden: "Hidden",
    editCommand: "Edit Command…",
    removeCommand: "Remove Command",
    commandCopied: "Command copied",
    pathCopied: "Path copied",
    errors: {
      unknownEntry: "This entry is no longer there. Scan the folders again.",
      unsafeName: (name: string, character: string) =>
        `cmd misreads the ${character} in ${name}. Rename it without ${character} to run it.`,
      notStarted: "Couldn't start the run.",
      missingProgram: (program: string) =>
        `Couldn't find ${program}. Install ${installName(program)}, then try again.`,
      notOpened: "Couldn't open it.",
      notCopied: "Couldn't copy to the clipboard.",
      nothingToUndo: "There is no apply left to undo.",
    },
  },
  /** Registry files: their status, Apply's toast, and Undo. */
  registry: {
    statuses: {
      applied: "Applied",
      notApplied: "Not Applied",
      partly: "Partly Applied",
      nothingToApply: "Nothing to Apply",
    },
    /** A status's hover text. */
    statusHints: {
      applied: "The registry already holds everything this file writes.",
      notApplied: "The registry holds none of what this file writes.",
      partly: "The registry holds some of what this file writes.",
      nothingToApply: "This file writes nothing: every line is a comment.",
    },
    applied: (name: string) => `Applied ${name}`,
    undone: (name: string) => `Undid ${name}`,
    /** The tab of an undo. */
    undoTitle: (name: string) => `Undo ${name}`,
    conflicts: {
      title: "Changed Since the Apply",
      body: (name: string) => `These changed after ${name} was applied. Undoing it overwrites them.`,
      defaultValue: "(Default)",
      /** A conflict on a key the file wrote, rather than a value. */
      key: "The Key",
      missing: "Missing",
      present: "Present",
      undoAnyway: "Undo Anyway",
      cancel: "Cancel",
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
  /** The selected entry's settings, in the details panel, each saved the moment it changes. */
  entrySettings: {
    title: "Settings",
    displayName: "Display Name",
    description: "Description",
    descriptionPlaceholder: "From the Script's Header",
    hidden: "Hidden",
    workingFolder: "Working Folder",
    workingFolderPlaceholder: "Its Own Folder",
    workingFolderHint: "Relative to the root, or absolute.",
    runMode: "Run Mode",
    modes: {
      terminal: "Terminal",
      detached: "Detached",
      elevated: "Elevated",
    },
    /** A run mode the entry's type can't run in, as its hover text. */
    notForThisType: "Not for This Type",
    interpreter: "Interpreter",
    /** What the Interpreter field holds when empty, per type that has one. */
    interpreterPlaceholders: { powerShell: "pwsh", python: "py" },
    interpreterHints: {
      powerShell: "The program it runs with: pwsh is PowerShell 7.",
      python: "The program it runs with: py, python, or a virtual environment's python.exe.",
    },
    confirm: "Confirm Before Running",
    ongoing: "Ongoing Script",
    ongoingHint: "Stops and closes its running tab without asking for confirmation.",
  },
  presets: {
    menu: "Presets",
    none: "No Presets Yet",
    saveAsPreset: "Save as Preset…",
    saveAsPresetTitle: "Save as Preset",
    name: "Preset Name",
    save: "Save",
    remove: (name: string) => `Remove ${name}`,
  },
  /** Custom commands: New Command… and Edit Command…. */
  commands: {
    new: "New Command…",
    newTitle: "New Command",
    editTitle: "Edit Command",
    name: "Name",
    command: "Command",
    commandHint: "Runs with PowerShell 7.",
    folder: "Folder",
    folderPlaceholder: "The Root",
    folderHint: "Relative to the root, or absolute.",
    description: "Description",
    save: "Save Command",
    cancel: "Cancel",
  },
  /** Roots' configs (.tcc.toml). */
  config: {
    /** The list's notice when a root's config doesn't parse. */
    broken: (root: string) => `The config of ${root} doesn't parse. Its last good settings stay in use until it's fixed.`,
    whereBroken: (path: string, line: number | null, message: string) =>
      line === null ? `${path}: ${message}` : `${path}, line ${line}: ${message}`,
    errors: {
      broken: "The config doesn't parse, so it wasn't changed. Fix the file, then try again.",
      nameTaken: (name: string) => `${name} is already taken. Pick another name.`,
      missing: (name: string) => `${name} isn't in the config anymore.`,
      emptyName: "The name is empty.",
      emptyCommand: "The command is empty.",
      bothExist: "Both the root and the app have a config.",
      notSaved: "Couldn't save the config. Try again.",
    },
    bothExist: {
      title: "Two Configs Found",
      body: "Both the folder and the app have a config for this root. The one not kept is renamed with .bak at its end.",
      keepRoot: "Keep the Folder's",
      keepApp: "Keep the App's",
      cancel: "Cancel",
    },
  },
  roots: {
    title: "Roots",
    addFolder: "Add Folder…",
    /** The folder dialog's title. */
    pickFolder: "Add a Folder",
    name: "Name",
    enabled: "Enabled",
    projectDepth: "Project Depth",
    projectDepthHint: "How many folder levels under the root name a project. All makes every folder a level.",
    allDepths: "All",
    remove: "Remove",
    confirmRemove: "Confirm",
    none: "No folder added yet.",
    ignoreGlobs: "Ignore Globs",
    ignoreGlobsHint: "One per line, relative to the root, such as Old/** or **/gradlew.bat. Saved when the field is left.",
    keepConfigInApp: "Keep Config in the App",
    keepConfigInAppHint: "Keeps its .tcc.toml in the app's data instead of the folder.",
    orphans: "Settings Without an Entry",
    orphansHint: "Their script was renamed, moved or deleted. Relink gives the settings to the script's new name.",
    relink: "Relink",
    relinkTo: (key: string) => `Relink to ${key}`,
    removeSettings: "Remove",
    errors: {
      notAFolder: "This folder can't be found. Pick another one.",
      alreadyAdded: (root: string) => `This folder is already added, as ${root}.`,
      insideRoot: (root: string) => `This folder is inside ${root}, which is already added. Its scripts already show.`,
      holdsRoot: (root: string) => `This folder holds ${root}, which is already added. Remove ${root} first to add it.`,
      unknownRoot: "This folder was already removed.",
      notSaved: "Couldn't save the settings. Try again.",
    },
  },
  /** Settings → Appearance: the theme, window backdrop, and accent, each taken at once. */
  appearance: {
    title: "Appearance",
    theme: "Theme",
    themeHint: "Auto follows Windows' own light or dark mode.",
    themes: { auto: "Auto", light: "Light", dark: "Dark" },
    backdrop: "Window Backdrop",
    backdrops: { mica: "Mica", acrylic: "Acrylic", solid: "Solid" },
    backdropOptionHints: {
      mica: "Windows 11's wallpaper-tinted backdrop.",
      micaUnavailable: "Requires Windows 11.",
      acrylic: "Frosted glass showing windows behind Terminal Control Center.",
      acrylicUnavailable: "Requires Windows 10 v1809 or newer.",
      solid: "Solid background matching your theme.",
    },
    backdropHint: "Applied live behind the window. Solid keeps an opaque background.",
    backdropHintNoMica:
      "Mica requires Windows 11. Acrylic shows windows behind Terminal Control Center; Solid keeps an opaque background.",
    backdropHintUnsupported: "Window backdrop effects require Windows 10 v1809 or newer. Using a solid background.",
    accent: "Accent Color",
    accentHint: "Colors primary buttons, focus rings, links and the favorite star.",
    accents: {
      blue: "Blue",
      indigo: "Indigo",
      teal: "Teal",
      green: "Green",
      amber: "Amber",
      rose: "Rose",
      purple: "Purple",
      custom: "Custom Color…",
    },
    customPicker: {
      dialog: "Custom Accent Color",
      saturationBrightness: "Saturation and Brightness",
      hue: "Hue",
      formatGroup: "Color Format",
      hex: "Hex Color",
      red: "Red",
      green: "Green",
      blue: "Blue",
      hslHue: "Hue",
      hslSaturation: "Saturation",
      hslLightness: "Lightness",
      copyHex: "Copy Hex",
      copyRgb: "Copy RGB",
      copyHsl: "Copy HSL",
      copied: "Copied",
      paste: "Paste Color",
      pasted: (hex: string) => `Pasted ${hex.toUpperCase()}`,
      pasteInvalid: "No Color in Clipboard",
      pasteUnavailable: "Clipboard Unavailable — Use Ctrl+V",
      swatchPicked: (hex: string) => `Picked · ${hex.toUpperCase()}`,
      swatchCurrent: (hex: string) => `Current · ${hex.toUpperCase()}`,
      swatchNormalized: "Normalized for Text Contrast",
      presetsGroup: "Preset Colors",
      noColor: "No Color",
      resetPrefix: "Default",
      reset: "Reset",
    },
    notSaved: "Couldn't save the setting. Try again.",
  },
  /** Settings → Notifications: desktop stacking overlay, fallback, cues, history, and events. */
  notifications: {
    title: "Notifications",
    desktopMode: "Desktop Notification Style",
    desktopModeHint: "Custom Stacking shows multiple alerts together; fullscreen and quiet hours are always respected.",
    modes: {
      custom: "Custom Stacking",
      native: "Windows Native",
      off: "Off",
    },
    corner: "Screen Corner",
    corners: {
      br: "Bottom-Right",
      tr: "Top-Right",
      bl: "Bottom-Left",
      tl: "Top-Left",
    },
    showCountdown: "Show Countdown Bar",
    sound: "Play Subtle Sound Cue",
    testSound: "Test Sound",
    keepHistory: "Keep Missed Alerts History",
    keepHistoryHint: "Shows the Notifications bell in the title bar and logs alerts suppressed during fullscreen or Do Not Disturb.",
    eventsTitle: "Notify When",
    notifySucceeded: "Run Succeeded While Away",
    notifyFailed: "Run Failed While Away",
    sendTest: "Send Test Notification",
    testSent: "Sent a test notification.",
    notSaved: "Couldn't save notification settings. Try again.",
    whatsNewTitle: (version: string) => `Updated to v${version}`,
    whatsNewBody: (previous: string) => `See what changed since v${previous}.`,
    whatsNewAction: "What's New",
  },
  /** Settings → About: the version and the data folder. */
  about: {
    title: "About",
    version: "Version",
    dataFolder: "Data Folder",
    dataFolderHint: "Settings, run history and registry undo files. Kept when the app is uninstalled.",
    openDataFolder: "Open Data Folder",
    notOpened: "Couldn't open the data folder.",
  },
  /** Settings → Sources: each script type on or off. */
  sources: {
    title: "Sources",
    hint: "A type that is off is never searched for or read. A root's .tcc.toml can override these in its [types] table.",
    entryCount: (count: number) => (count === 1 ? "1 Entry" : `${count} Entries`),
    off: "Off",
    notSaved: "Couldn't save the setting. Try again.",
  },
  /** Virtual folders: app-wide groups of entries across roots. */
  virtualFolders: {
    new: "New Virtual Folder…",
    newTitle: "New Virtual Folder",
    edit: "Edit…",
    editTitle: "Edit Virtual Folder",
    editFolder: "Edit Folder…",
    rename: "Rename",
    renameTitle: "Rename Virtual Folder",
    delete: "Delete",
    deleteTitle: "Delete Virtual Folder?",
    deleteBody: (name: string) =>
      `Delete "${name}"? Only the virtual folder is removed; your scripts and files are not touched.`,
    name: "Name",
    namePlaceholder: "Build Portable",
    rules: "Pattern Rules",
    rulesPlaceholder: "*Build-Portable*",
    rulesHint:
      "Optional. One glob pattern per line, matched case-insensitively against entry names and relative paths.",
    create: "Create",
    save: "Save",
    cancel: "Cancel",
    done: "Done",
    manage: "Manage…",
    assignTitle: "Virtual Folders",
    assignEmpty: "No virtual folders yet. Create one to group scripts across folders.",
    matchedByRule: "Matched by Rule",
    errors: {
      emptyName: "Enter a name for the virtual folder.",
      nameTaken: (name: string) => `A virtual folder named "${name}" already exists.`,
      invalidPattern: (pattern: string) => `The pattern "${pattern}" is not a valid glob.`,
      unknownFolder: "This virtual folder was already deleted.",
      notSaved: "Couldn't save the virtual folders. Try again.",
    },
  },
}

/** What to install when a run's program is missing, by the name the run gave it. */
function installName(program: string): string {
  const known: Record<string, string> = {
    pwsh: "PowerShell 7",
    powershell: "Windows PowerShell",
    py: "Python with its py launcher",
    python: "Python",
    bash: "Git for Windows",
    cargo: "Rust",
    dotnet: "the .NET SDK",
    npm: "Node.js",
    AutoHotkey: "AutoHotkey",
  }
  return known[program] ?? program
}
