import type { Entry } from "./bindings/Entry"

/** What an entry has when its root's config says nothing of it, for tests to build entries from. */
export const UNCONFIGURED: Pick<
  Entry,
  | "mode"
  | "confirm"
  | "ongoing"
  | "favorite"
  | "hidden"
  | "presets"
  | "settings"
  | "customIcon"
  | "smartIcon"
  | "command"
  | "registryStatus"
> = {
  registryStatus: null,
  mode: "terminal",
  confirm: false,
  ongoing: false,
  favorite: false,
  hidden: false,
  presets: [],
  customIcon: null,
  smartIcon: null,
  settings: {
    name: null,
    description: null,
    favorite: false,
    hidden: false,
    folder: null,
    mode: null,
    interpreter: null,
    confirm: null,
    ongoing: null,
    presets: [],
    icon: null,
    iconColor: null,
  },
  command: null,
}
