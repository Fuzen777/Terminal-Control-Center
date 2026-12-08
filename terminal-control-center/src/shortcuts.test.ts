import { describe, expect, it } from "vitest"
import {
  belongsToApp,
  isTextEntry,
  keepsPageMenu,
  neighborRun,
  pressedShortcut,
  shortcutKeys,
  typesIntoSearch,
  windowShortcut,
  type KeyPress,
} from "./shortcuts"

describe("a text entry", () => {
  it("is a text field, a select or anything editable", () => {
    expect(isTextEntry({ tagName: "INPUT", type: "text" })).toBe(true)
    expect(isTextEntry({ tagName: "INPUT", type: "search" })).toBe(true)
    expect(isTextEntry({ tagName: "TEXTAREA" })).toBe(true)
    expect(isTextEntry({ tagName: "SELECT" })).toBe(true)
    expect(isTextEntry({ tagName: "DIV", isContentEditable: true })).toBe(true)
  })

  it("isn't a checkbox, a button or the page", () => {
    expect(isTextEntry({ tagName: "INPUT", type: "checkbox" })).toBe(false)
    expect(isTextEntry({ tagName: "BUTTON", type: "button" })).toBe(false)
    expect(isTextEntry({ tagName: "BODY", isContentEditable: false })).toBe(false)
    expect(isTextEntry(null)).toBe(false)
  })
})

describe("the WebView's right-click menu", () => {
  it("stays only in text fields and over selected text", () => {
    expect(keepsPageMenu({ tagName: "INPUT", type: "text" }, "")).toBe(true)
    expect(keepsPageMenu({ tagName: "TEXTAREA" }, "")).toBe(true)
    expect(keepsPageMenu({ tagName: "DIV" }, "Some title")).toBe(true)
    expect(keepsPageMenu({ tagName: "DIV" }, "")).toBe(false)
    expect(keepsPageMenu({ tagName: "DIV" }, "  ")).toBe(false)
    expect(keepsPageMenu({ tagName: "SELECT" }, "")).toBe(false)
    expect(keepsPageMenu({ tagName: "BUTTON", type: "button" }, "")).toBe(false)
    expect(keepsPageMenu(null, "")).toBe(false)
  })
})

describe("a shortcut", () => {
  const press = (keyCode: number, modifiers: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>>) => ({
    keyCode,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...modifiers,
  })

  it("is read by virtual key, whatever the layout types", () => {
    expect(pressedShortcut(press(84, { ctrlKey: true, shiftKey: true }))).toEqual({
      ctrl: true,
      alt: false,
      shift: true,
      win: false,
      keyCode: 84,
    })
  })

  it("isn't made while only modifiers are down", () => {
    expect(pressedShortcut(press(17, { ctrlKey: true }))).toBeNull()
    expect(pressedShortcut(press(91, { metaKey: true }))).toBeNull()
  })

  it("names its keys in order", () => {
    expect(shortcutKeys({ ctrl: true, alt: false, shift: true, win: false, keyCode: 84 })).toEqual(["Ctrl", "Shift", "T"])
    expect(shortcutKeys({ ctrl: false, alt: false, shift: false, win: true, keyCode: 32 })).toEqual(["Win", "Space"])
    expect(shortcutKeys({ ctrl: false, alt: true, shift: false, win: false, keyCode: 120 })).toEqual(["Alt", "F9"])
    expect(shortcutKeys({ ctrl: true, alt: false, shift: false, win: false, keyCode: 53 })).toEqual(["Ctrl", "5"])
  })
})

/** A key press with these modifiers held; `key` is what the layout types. */
function press(keyCode: number, key: string, held: Partial<Record<"ctrl" | "alt" | "shift" | "win", boolean>> = {}): KeyPress {
  return {
    keyCode,
    key,
    ctrlKey: held.ctrl ?? false,
    altKey: held.alt ?? false,
    shiftKey: held.shift ?? false,
    metaKey: held.win ?? false,
  }
}

describe("the window's shortcuts", () => {
  it("are read by virtual key, whatever the layout types", () => {
    // BÉPO on AZERTY's virtual keys: the F key types "e", J types "t".
    expect(windowShortcut(press(70, "e", { ctrl: true }), false)).toBe("focusSearch")
    expect(windowShortcut(press(74, "T", { ctrl: true, shift: true }), false)).toBe("togglePanel")
    expect(windowShortcut(press(74, "T", { ctrl: true, shift: true }), true)).toBe("togglePanel")
  })

  it("cycle the run tabs with Ctrl+Tab, anywhere", () => {
    expect(windowShortcut(press(9, "Tab", { ctrl: true }), true)).toBe("nextRun")
    expect(windowShortcut(press(9, "Tab", { ctrl: true, shift: true }), false)).toBe("previousRun")
    expect(windowShortcut(press(9, "Tab"), false)).toBeNull()
  })

  it("leave Ctrl+F to a terminal, and find or close only in one", () => {
    expect(windowShortcut(press(70, "f", { ctrl: true }), true)).toBeNull()
    expect(windowShortcut(press(70, "F", { ctrl: true, shift: true }), true)).toBe("findInTerminal")
    expect(windowShortcut(press(70, "F", { ctrl: true, shift: true }), false)).toBeNull()
    expect(windowShortcut(press(87, "W", { ctrl: true, shift: true }), true)).toBe("closeRun")
    expect(windowShortcut(press(87, "W", { ctrl: true, shift: true }), false)).toBeNull()
  })

  it("never take AltGr, which is Ctrl and Alt together", () => {
    expect(windowShortcut(press(70, "@", { ctrl: true, alt: true }), false)).toBeNull()
    expect(belongsToApp(press(87, "€", { ctrl: true, alt: true, shift: true }))).toBe(false)
  })
})

describe("a terminal's keys", () => {
  it("reach the script, except Ctrl+Tab and Ctrl+Shift chords", () => {
    for (const [keyCode, key] of [
      [67, "c"],
      [82, "r"],
      [76, "l"],
      [68, "d"],
      [70, "f"],
    ] as const) {
      expect(belongsToApp(press(keyCode, key, { ctrl: true }))).toBe(false)
    }
    expect(belongsToApp(press(9, "Tab", { ctrl: true }))).toBe(true)
    expect(belongsToApp(press(70, "F", { ctrl: true, shift: true }))).toBe(true)
    expect(belongsToApp(press(78, "N", { shift: true }))).toBe(false)
  })
})

describe("typing into the search", () => {
  it("takes one character, with or without Shift or AltGr", () => {
    expect(typesIntoSearch(press(65, "a"))).toBe(true)
    expect(typesIntoSearch(press(65, "A", { shift: true }))).toBe(true)
    expect(typesIntoSearch(press(69, "€", { ctrl: true, alt: true }))).toBe(true)
    expect(typesIntoSearch(press(50, "é"))).toBe(true)
  })

  it("leaves keys that type nothing, Space and shortcuts alone", () => {
    expect(typesIntoSearch(press(13, "Enter"))).toBe(false)
    expect(typesIntoSearch(press(40, "ArrowDown"))).toBe(false)
    expect(typesIntoSearch(press(32, " "))).toBe(false)
    expect(typesIntoSearch(press(65, "a", { ctrl: true }))).toBe(false)
    expect(typesIntoSearch(press(65, "a", { alt: true }))).toBe(false)
    expect(typesIntoSearch(press(65, "a", { win: true }))).toBe(false)
    expect(typesIntoSearch(press(222, "Dead"))).toBe(false)
  })
})

describe("the next run tab", () => {
  it("goes round, either way", () => {
    expect(neighborRun(["a", "b", "c"], "c", 1)).toBe("a")
    expect(neighborRun(["a", "b", "c"], "a", -1)).toBe("c")
    expect(neighborRun(["a", "b", "c"], "b", 1)).toBe("c")
  })

  it("starts at an end when none is shown, and is none without runs", () => {
    expect(neighborRun(["a", "b"], null, 1)).toBe("a")
    expect(neighborRun(["a", "b"], null, -1)).toBe("b")
    expect(neighborRun([], null, 1)).toBeNull()
  })
})