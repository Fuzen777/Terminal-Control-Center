import {
  Braces,
  Code,
  DollarSign,
  FileCog,
  Keyboard,
  Package,
  SquareChevronRight,
  SquareTerminal,
  Hash,
  Box,
  Wrench,
  type LucideIcon,
} from "lucide-react"
import type { Entry } from "./bindings/Entry"
import type { ProviderId } from "./bindings/ProviderId"
import { strings } from "./strings"

/** Each script type's icon, the same in every place it shows. */
export const providerIcons: Record<ProviderId, LucideIcon> = {
  powerShell: SquareChevronRight,
  batch: SquareTerminal,
  registry: FileCog,
  vbScript: Code,
  autoHotkey: Keyboard,
  bash: DollarSign,
  python: Braces,
  npm: Package,
  cargo: Box,
  dotNet: Hash,
  custom: Wrench,
}

/** Each type's name, in the order Settings → Sources lists them. */
export const providerOrder = Object.keys(strings.providers) as ProviderId[]

export function providerLabel(provider: ProviderId): string {
  return strings.providers[provider]
}

/** Whether the entry can run: not a registry file that writes nothing. */
export function canRun(entry: Entry): boolean {
  return entry.registryStatus !== "nothingToApply"
}

/** What its Run is called: Apply for a registry file. */
export function runLabel(entry: Entry): string {
  return entry.provider === "registry" ? strings.entry.apply : strings.entry.run
}
