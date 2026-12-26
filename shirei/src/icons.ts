import {
  Activity,
  AppWindow,
  Archive,
  Award,
  Bell,
  Bolt,
  BookOpen,
  Bot,
  Box,
  Braces,
  Bug,
  Calendar,
  Camera,
  Check,
  CircleCheck,
  Clock,
  Cloud,
  Code,
  Cog,
  Compass,
  Cpu,
  Database,
  Download,
  Eye,
  FileCode,
  FileCog,
  FileText,
  Film,
  Flame,
  FlaskConical,
  Folder,
  FolderCog,
  FolderOpen,
  Gamepad2,
  Gauge,
  GitBranch,
  GitPullRequest,
  Globe,
  Hammer,
  HardDrive,
  Heart,
  Home,
  Image,
  Key,
  Keyboard,
  Layers,
  LayoutGrid,
  Lightbulb,
  Link,
  Lock,
  Mail,
  MapPin,
  Mic,
  Monitor,
  Music,
  Network,
  Package,
  Palette,
  Play,
  Plug,
  Power,
  RefreshCw,
  Rocket,
  Save,
  Scissors,
  Search,
  Send,
  Server,
  Settings,
  Shield,
  ShieldCheck,
  Sparkles,
  SquareTerminal,
  Star,
  Sword,
  Tag,
  Terminal,
  Trash2,
  Upload,
  User,
  Wand2,
  Wifi,
  Wrench,
  Zap,
  type LucideIcon,
} from "lucide-react"
import type { Entry } from "./bindings/Entry"
import type { FolderIcon } from "./bindings/FolderIcon"
import type { IconColor } from "./bindings/IconColor"
import type { IconSpec } from "./bindings/IconSpec"
import type { ProviderId } from "./bindings/ProviderId"
import type { ResolvedIcon } from "./bindings/ResolvedIcon"
import type { RootId } from "./bindings/RootId"
import type { Place } from "./places"
import { providerIcons } from "./providers"
import { strings } from "./strings"

export interface IconCatalogEntry {
  name: string
  label: string
  icon: LucideIcon
  aliases: readonly string[]
}

/** Curated searchable subset of Lucide icons (~84 icons) keeping bundle size tree-shaken. */
export const ICON_CATALOG: readonly IconCatalogEntry[] = [
  { name: "activity", label: "Activity", icon: Activity, aliases: ["pulse", "monitor", "stats"] },
  { name: "app-window", label: "App Window", icon: AppWindow, aliases: ["app", "apps", "ui", "window"] },
  { name: "archive", label: "Archive", icon: Archive, aliases: ["zip", "7z", "extract", "backup"] },
  { name: "award", label: "Award", icon: Award, aliases: ["badge", "trophy"] },
  { name: "bell", label: "Bell", icon: Bell, aliases: ["alert", "notify"] },
  { name: "bolt", label: "Bolt", icon: Bolt, aliases: ["nut", "hardware", "settings"] },
  { name: "book-open", label: "Book", icon: BookOpen, aliases: ["docs", "notes", "wiki", "manual"] },
  { name: "bot", label: "Bot", icon: Bot, aliases: ["ai", "agent", "auto"] },
  { name: "box", label: "Box", icon: Box, aliases: ["cube", "cargo", "crate"] },
  { name: "braces", label: "Braces", icon: Braces, aliases: ["json", "code", "python"] },
  { name: "bug", label: "Bug", icon: Bug, aliases: ["debug", "fix", "issue"] },
  { name: "calendar", label: "Calendar", icon: Calendar, aliases: ["schedule", "date", "daily"] },
  { name: "camera", label: "Camera", icon: Camera, aliases: ["photo", "screenshot"] },
  { name: "check", label: "Check", icon: Check, aliases: ["done", "ok", "verify"] },
  { name: "circle-check", label: "Circle Check", icon: CircleCheck, aliases: ["check", "verify", "pass", "validate"] },
  { name: "clock", label: "Clock", icon: Clock, aliases: ["timer", "cron", "history"] },
  { name: "cloud", label: "Cloud", icon: Cloud, aliases: ["sync", "remote", "backup"] },
  { name: "code", label: "Code", icon: Code, aliases: ["script", "dev", "vbscript"] },
  { name: "cog", label: "Cog", icon: Cog, aliases: ["gear", "config", "options"] },
  { name: "compass", label: "Compass", icon: Compass, aliases: ["explore", "browse"] },
  { name: "cpu", label: "CPU", icon: Cpu, aliases: ["chip", "hardware", "build"] },
  { name: "database", label: "Database", icon: Database, aliases: ["db", "sql", "sqlite", "data"] },
  { name: "download", label: "Download", icon: Download, aliases: ["fetch", "pull", "import"] },
  { name: "eye", label: "Eye", icon: Eye, aliases: ["watch", "preview", "view"] },
  { name: "file-code", label: "File Code", icon: FileCode, aliases: ["script", "source"] },
  { name: "file-cog", label: "File Cog", icon: FileCog, aliases: ["registry", "reg", "config"] },
  { name: "file-text", label: "File Text", icon: FileText, aliases: ["doc", "readme", "log"] },
  { name: "film", label: "Film", icon: Film, aliases: ["video", "media", "movie"] },
  { name: "flame", label: "Flame", icon: Flame, aliases: ["dev", "hot", "serve", "watch", "live"] },
  { name: "flask-conical", label: "Flask", icon: FlaskConical, aliases: ["test", "spec", "lab", "experiment"] },
  { name: "folder", label: "Folder", icon: Folder, aliases: ["dir", "directory"] },
  { name: "folder-cog", label: "Folder Cog", icon: FolderCog, aliases: ["project", "config"] },
  { name: "folder-open", label: "Folder Open", icon: FolderOpen, aliases: ["open", "browse"] },
  { name: "gamepad-2", label: "Gamepad", icon: Gamepad2, aliases: ["game", "games", "mod", "mods", "play"] },
  { name: "gauge", label: "Gauge", icon: Gauge, aliases: ["perf", "benchmark", "speed"] },
  { name: "git-branch", label: "Git Branch", icon: GitBranch, aliases: ["git", "repo", "branch"] },
  { name: "git-pull-request", label: "Pull Request", icon: GitPullRequest, aliases: ["git", "pr", "merge", "pull"] },
  { name: "globe", label: "Globe", icon: Globe, aliases: ["web", "site", "browser", "http"] },
  { name: "hammer", label: "Hammer", icon: Hammer, aliases: ["build", "compile", "make", "craft"] },
  { name: "hard-drive", label: "Hard Drive", icon: HardDrive, aliases: ["disk", "drive", "storage"] },
  { name: "heart", label: "Heart", icon: Heart, aliases: ["health", "love", "fav"] },
  { name: "home", label: "Home", icon: Home, aliases: ["house", "main", "root"] },
  { name: "image", label: "Image", icon: Image, aliases: ["photo", "picture", "media", "icon"] },
  { name: "key", label: "Key", icon: Key, aliases: ["auth", "token", "secret"] },
  { name: "keyboard", label: "Keyboard", icon: Keyboard, aliases: ["hotkey", "autohotkey", "ahk", "shortcut"] },
  { name: "layers", label: "Layers", icon: Layers, aliases: ["stack", "docker", "bundle"] },
  { name: "layout-grid", label: "Grid", icon: LayoutGrid, aliases: ["tiles", "dashboard", "cards"] },
  { name: "lightbulb", label: "Lightbulb", icon: Lightbulb, aliases: ["idea", "tip"] },
  { name: "link", label: "Link", icon: Link, aliases: ["url", "shortcut"] },
  { name: "lock", label: "Lock", icon: Lock, aliases: ["security", "private", "password"] },
  { name: "mail", label: "Mail", icon: Mail, aliases: ["email", "message"] },
  { name: "map-pin", label: "Pin", icon: MapPin, aliases: ["location", "place"] },
  { name: "mic", label: "Mic", icon: Mic, aliases: ["audio", "voice", "record"] },
  { name: "monitor", label: "Monitor", icon: Monitor, aliases: ["screen", "display", "desktop"] },
  { name: "music", label: "Music", icon: Music, aliases: ["audio", "sound"] },
  { name: "network", label: "Network", icon: Network, aliases: ["lan", "dns", "net"] },
  { name: "package", label: "Package", icon: Package, aliases: ["portable", "npm", "pack", "install", "bundle"] },
  { name: "palette", label: "Palette", icon: Palette, aliases: ["theme", "color", "design"] },
  { name: "play", label: "Play", icon: Play, aliases: ["run", "start", "launch"] },
  { name: "plug", label: "Plug", icon: Plug, aliases: ["plugin", "addon", "connect"] },
  { name: "power", label: "Power", icon: Power, aliases: ["restart", "reboot", "shutdown"] },
  { name: "refresh-cw", label: "Refresh", icon: RefreshCw, aliases: ["reload", "sync", "update"] },
  { name: "rocket", label: "Rocket", icon: Rocket, aliases: ["release", "deploy", "publish", "launch"] },
  { name: "save", label: "Save", icon: Save, aliases: ["backup", "store", "export"] },
  { name: "scissors", label: "Scissors", icon: Scissors, aliases: ["trim", "cut", "prune"] },
  { name: "search", label: "Search", icon: Search, aliases: ["find", "inspect"] },
  { name: "send", label: "Send", icon: Send, aliases: ["push", "upload", "share"] },
  { name: "server", label: "Server", icon: Server, aliases: ["host", "service", "daemon"] },
  { name: "settings", label: "Settings", icon: Settings, aliases: ["config", "prefs", "gear"] },
  { name: "shield", label: "Shield", icon: Shield, aliases: ["security", "windows", "protect"] },
  { name: "shield-check", label: "Shield Check", icon: ShieldCheck, aliases: ["telemetry", "system", "privacy", "safe"] },
  { name: "sparkles", label: "Sparkles", icon: Sparkles, aliases: ["lint", "format", "fmt", "clean", "polish", "ai"] },
  { name: "square-terminal", label: "Console", icon: SquareTerminal, aliases: ["cmd", "shell", "batch"] },
  { name: "star", label: "Star", icon: Star, aliases: ["favorite", "bookmark"] },
  { name: "sword", label: "Sword", icon: Sword, aliases: ["game", "mod", "rpg"] },
  { name: "tag", label: "Tag", icon: Tag, aliases: ["label", "version"] },
  { name: "terminal", label: "Terminal", icon: Terminal, aliases: ["cli", "prompt", "powershell", "bash"] },
  { name: "trash-2", label: "Trash", icon: Trash2, aliases: ["clean", "delete", "remove", "uninstall", "prune"] },
  { name: "upload", label: "Upload", icon: Upload, aliases: ["push", "publish"] },
  { name: "user", label: "User", icon: User, aliases: ["profile", "account"] },
  { name: "wand-2", label: "Wand", icon: Wand2, aliases: ["magic", "auto", "transform"] },
  { name: "wifi", label: "Wi-Fi", icon: Wifi, aliases: ["network", "wireless"] },
  { name: "wrench", label: "Wrench", icon: Wrench, aliases: ["tool", "tools", "fix", "repair", "setup"] },
  { name: "zap", label: "Zap", icon: Zap, aliases: ["fast", "power", "trigger", "lightning"] },
]

const ICON_BY_NAME = new Map<string, LucideIcon>(ICON_CATALOG.map((entry) => [entry.name, entry.icon]))

export function lucideIconByName(name: string): LucideIcon | undefined {
  return ICON_BY_NAME.get(name)
}

export function filterIconCatalog(query: string): readonly IconCatalogEntry[] {
  const needle = query.trim().toLowerCase()
  if (needle === "") return ICON_CATALOG
  return ICON_CATALOG.filter(
    (item) =>
      item.name.includes(needle) ||
      item.label.toLowerCase().includes(needle) ||
      item.aliases.some((alias) => alias.includes(needle)),
  )
}

export const ICON_COLORS: readonly IconColor[] = ["blue", "teal", "green", "amber", "rose", "purple", "neutral"]

/** Token-backed badge classes (surface + icon color + border) for each semantic icon color. */
export function iconColorClasses(color: IconColor | null | undefined): string {
  switch (color) {
    case "blue":
      return "bg-icon-blue-bg text-icon-blue border-icon-blue-border"
    case "teal":
      return "bg-icon-teal-bg text-icon-teal border-icon-teal-border"
    case "green":
      return "bg-icon-green-bg text-icon-green border-icon-green-border"
    case "amber":
      return "bg-icon-amber-bg text-icon-amber border-icon-amber-border"
    case "rose":
      return "bg-icon-rose-bg text-icon-rose border-icon-rose-border"
    case "purple":
      return "bg-icon-purple-bg text-icon-purple border-icon-purple-border"
    case "neutral":
    default:
      return "bg-icon-neutral-bg text-icon-neutral border-icon-neutral-border"
  }
}

/** Token-backed solid swatch fill class for the color picker row. */
export function iconSwatchClass(color: IconColor): string {
  switch (color) {
    case "blue":
      return "bg-icon-blue"
    case "teal":
      return "bg-icon-teal"
    case "green":
      return "bg-icon-green"
    case "amber":
      return "bg-icon-amber"
    case "rose":
      return "bg-icon-rose"
    case "purple":
      return "bg-icon-purple"
    case "neutral":
      return "bg-icon-neutral"
  }
}

/** Token-backed bare text color class (used in compact sidebar rows). */
export function iconTextClass(color: IconColor | null | undefined): string {
  switch (color) {
    case "blue":
      return "text-icon-blue"
    case "teal":
      return "text-icon-teal"
    case "green":
      return "text-icon-green"
    case "amber":
      return "text-icon-amber"
    case "rose":
      return "text-icon-rose"
    case "purple":
      return "text-icon-purple"
    case "neutral":
    default:
      return "text-fg-muted"
  }
}

export const CURATED_EMOJIS: readonly string[] = [
  "📦",
  "🔥",
  "🛠️",
  "🚀",
  "✅",
  "🧪",
  "✨",
  "🧹",
  "🛡️",
  "🎮",
  "⚡",
  "📁",
  "🔧",
  "💎",
  "🎯",
  "🗂️",
  "🔒",
  "🌐",
  "📊",
  "🧩",
  "⭐",
  "🎵",
  "🎬",
  "💾",
]

/** Formats an `IconSpec` to the `.shirei.toml` / `settings.json` `<scheme>:<value>` string. */
export function formatStoredIcon(spec: IconSpec): string {
  switch (spec.kind) {
    case "lucide":
      return `lucide:${spec.name}`
    case "emoji":
      return `emoji:${spec.value}`
    case "file":
      return `file:${spec.path.replace(/\\/g, "/")}`
    case "asset":
      return `asset:${spec.id}`
  }
}

/** Builds a sandboxed `shirei-icon` URL for a file or cached asset spec. */
export function iconImageUrl(spec: IconSpec): string | null {
  if (spec.kind === "asset") {
    return `http://shirei-icon.localhost/asset/${encodeURIComponent(spec.id)}`
  }
  if (spec.kind === "file") {
    const encodedPath = spec.path
      .split("/")
      .map((segment) => encodeURIComponent(segment))
      .join("/")
    return `http://shirei-icon.localhost/root/${encodeURIComponent(spec.root)}/${encodedPath}`
  }
  return null
}

/** Looks up the resolved icon for a specific folder node (`folders = []` for the root itself). */
export function folderIconFor(
  root: RootId,
  folders: readonly string[],
  folderIcons: readonly FolderIcon[],
): ResolvedIcon | null {
  const match = folderIcons.find(
    (item) =>
      item.root === root &&
      item.folders.length === folders.length &&
      item.folders.every((part, index) => part === folders[index]),
  )
  return match?.icon ?? null
}

/** Finds the deepest ancestor folder/project icon that is a logo (Custom, `desktop.ini`, or Project File).
 * Smart-keyword category icons are intentionally skipped for entry inheritance so generic categories like `Apps`
 * never stamp onto every script inside them. */
export function findInheritedFolderIcon(entry: Entry, folderIcons: readonly FolderIcon[]): ResolvedIcon | null {
  for (let len = entry.project.length; len >= 0; len -= 1) {
    const candidate = folderIconFor(entry.key.root, entry.project.slice(0, len), folderIcons)
    if (
      candidate &&
      (candidate.source === "custom" || candidate.source === "desktopIni" || candidate.source === "projectFile")
    ) {
      return candidate
    }
  }
  return null
}

/** Whether the current view focuses on a single project (flipping icons cleanly to colored action emphasis). */
export function isSingleProjectContext(
  place: Place,
  searching: boolean,
  entries: readonly Entry[],
  allFolderIcons: readonly FolderIcon[] = [],
): boolean {
  if (searching || place.kind !== "folder" || place.folders.length === 0 || entries.length === 0) {
    return false
  }
  const first = entries[0]
  const sameProject = entries.every(
    (entry) =>
      entry.key.root === first.key.root &&
      entry.project.length === first.project.length &&
      entry.project.every((segment, index) => segment === first.project[index]),
  )
  if (sameProject) return true
  const ownIcon = folderIconFor(place.root, place.folders, allFolderIcons)
  return Boolean(
    ownIcon &&
      (ownIcon.source === "custom" || ownIcon.source === "desktopIni" || ownIcon.source === "projectFile") &&
      entries.every((entry) =>
        place.folders.every((segment, index) => entry.project[index] === segment),
      ),
  )
}

export interface EntryVisual {
  primary: ResolvedIcon
  subBadge: ResolvedIcon | null
}

/** Provider icon wrapped as a `ResolvedIcon` fallback. */
export function providerDefaultIcon(provider: ProviderId): ResolvedIcon {
  return {
    spec: { kind: "lucide", name: providerFallbackName(provider) },
    color: null,
    source: "providerDefault",
    sourceDetail: null,
  }
}

function providerFallbackName(provider: ProviderId): string {
  switch (provider) {
    case "powerShell":
      return "terminal"
    case "batch":
      return "square-terminal"
    case "registry":
      return "file-cog"
    case "vbScript":
      return "code"
    case "autoHotkey":
      return "keyboard"
    case "bash":
      return "terminal"
    case "python":
      return "braces"
    case "npm":
      return "package"
    case "cargo":
      return "box"
    case "dotNet":
      return "code"
    case "custom":
      return "wrench"
  }
}

/** Resolves the exact primary icon and optional corner sub-badge for an entry under Layered D + C (Context-Smart). */
export function resolveEntryVisual(
  entry: Entry,
  folderIcons: readonly FolderIcon[],
  singleProject: boolean,
): EntryVisual {
  // Layer 1: Explicit per-entry override always wins.
  if (entry.customIcon) {
    return { primary: entry.customIcon, subBadge: null }
  }
  const fallback = providerDefaultIcon(entry.provider)
  // Single-project flip: show the colored smart action icon cleanly with no duplicate project stamp.
  if (singleProject) {
    return { primary: entry.smartIcon ?? fallback, subBadge: null }
  }
  // Mixed views: show the inherited project/folder logo with a smart action corner sub-badge.
  const inherited = findInheritedFolderIcon(entry, folderIcons)
  if (inherited) {
    return { primary: inherited, subBadge: entry.smartIcon ?? fallback }
  }
  return { primary: entry.smartIcon ?? fallback, subBadge: null }
}

/** Human-readable label describing where a resolved icon came from. */
export function formatIconSource(icon: ResolvedIcon | null): string {
  if (!icon) return strings.icons.sources.providerDefault
  switch (icon.source) {
    case "custom":
      return strings.icons.sources.custom
    case "desktopIni":
      return strings.icons.sources.desktopIni
    case "projectFile":
      return strings.icons.sources.projectFile(icon.sourceDetail)
    case "smartKeyword":
      return strings.icons.sources.smartKeyword(icon.sourceDetail)
    case "providerDefault":
      return strings.icons.sources.providerDefault
  }
}

/** Returns the Lucide icon component for a `ResolvedIcon` (using provider icon for default fallback). */
export function resolveLucideComponent(icon: ResolvedIcon, provider?: ProviderId): LucideIcon {
  if (icon.source === "providerDefault" && provider) {
    return providerIcons[provider]
  }
  if (icon.spec.kind === "lucide") {
    return lucideIconByName(icon.spec.name) ?? (provider ? providerIcons[provider] : Wrench)
  }
  return provider ? providerIcons[provider] : Wrench
}
