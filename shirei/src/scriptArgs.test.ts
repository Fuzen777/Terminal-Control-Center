import { describe, expect, it } from "vitest"
import type { Entry } from "./bindings/Entry"
import type { PowerShellParameter } from "./bindings/PowerShellParameter"
import {
  DEFAULT_DETAILS_SECTIONS,
  DETAILS_SECTIONS_KEY,
  hasCustomSettings,
  parsePowerShellArgs,
  readDetailsSections,
  saveDetailsSections,
  updatePowerShellSwitch,
  updatePowerShellValue,
} from "./scriptArgs"

const params: PowerShellParameter[] = [
  { name: "Worktree", kind: "value", typeName: "string", defaultValue: null, description: null, mandatory: true },
  { name: "TargetDir", kind: "value", typeName: "string", defaultValue: null, description: null, mandatory: false },
  { name: "WhatIf", kind: "switch", typeName: null, defaultValue: null, description: null, mandatory: false },
  { name: "Force", kind: "switch", typeName: null, defaultValue: null, description: null, mandatory: false },
]

describe("scriptArgs", () => {
  it("parses switches, inline values, and quoted values case-insensitively", () => {
    const parsed = parsePowerShellArgs(
      `-worktree "C:\\My Folder\\wt" -TargetDir:out -whatif -force:$false --unknown extra`,
      params,
    )
    expect(parsed.values).toEqual({
      Worktree: "C:\\My Folder\\wt",
      TargetDir: "out",
    })
    expect(parsed.switches).toEqual({
      WhatIf: true,
      Force: false,
    })
  })

  it("toggles switches while preserving unrelated args and removing duplicates", () => {
    expect(updatePowerShellSwitch(`-Worktree alpha -WhatIf -whatif:$false`, "WhatIf", false)).toBe("-Worktree alpha")
    expect(updatePowerShellSwitch(`-Worktree alpha`, "WhatIf", true)).toBe("-Worktree alpha -WhatIf")
    expect(updatePowerShellSwitch(``, "Force", true)).toBe("-Force")
  })

  it("updates, quotes, appends, and clears value parameters cleanly", () => {
    expect(updatePowerShellValue(`-WhatIf`, "Worktree", "C:\\My Tree", params)).toBe(
      `-WhatIf -Worktree "C:\\My Tree"`,
    )
    expect(updatePowerShellValue(`-Worktree old -WhatIf`, "Worktree", "new", params)).toBe(
      `-Worktree new -WhatIf`,
    )
    expect(updatePowerShellValue(`-Worktree:old -WhatIf`, "Worktree", "new path", params)).toBe(
      `-Worktree "new path" -WhatIf`,
    )
    expect(updatePowerShellValue(`-Worktree "my wt" -WhatIf`, "Worktree", "", params)).toBe(`-WhatIf`)
    expect(updatePowerShellValue(`-Worktree -WhatIf`, "Worktree", "", params)).toBe(`-WhatIf`)
  })

  it("detects custom entry settings overrides", () => {
    const base: Entry = {
      key: { root: "root-1", path: "Scripts/Test.ps1", task: null },
      provider: "powerShell",
      name: "Test",
      project: [],
      subfolders: [],
      summary: "",
      description: "",
      mode: "terminal",
      confirm: false,
      ongoing: false,
      favorite: false,
      hidden: false,
      presets: [],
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
      customIcon: null,
      smartIcon: null,
      command: null,
      registryStatus: null,
      lastRun: null,
      runCount: 0,
    }
    expect(hasCustomSettings(base)).toBe(false)
    expect(hasCustomSettings({ ...base, settings: { ...base.settings, favorite: true } })).toBe(false)
    expect(hasCustomSettings({ ...base, settings: { ...base.settings, mode: "elevated" } })).toBe(true)
    expect(hasCustomSettings({ ...base, settings: { ...base.settings, hidden: true } })).toBe(true)
    expect(hasCustomSettings({ ...base, settings: { ...base.settings, ongoing: false } })).toBe(true)
    expect(hasCustomSettings({ ...base, settings: { ...base.settings, icon: "lucide:rocket" } })).toBe(true)
  })

  it("persists and recovers collapsible details sections", () => {
    const map = new Map<string, string>()
    const storage = {
      getItem: (key: string) => map.get(key) ?? null,
      setItem: (key: string, value: string) => {
        map.set(key, value)
      },
    }
    expect(readDetailsSections(storage)).toEqual(DEFAULT_DETAILS_SECTIONS)
    saveDetailsSections({ settings: true, source: false }, storage)
    expect(readDetailsSections(storage)).toEqual({ settings: true, source: false })
    map.set(DETAILS_SECTIONS_KEY, "{broken")
    expect(readDetailsSections(storage)).toEqual(DEFAULT_DETAILS_SECTIONS)
  })
})
