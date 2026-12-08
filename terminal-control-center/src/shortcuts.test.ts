import { describe, expect, it } from "vitest"
import { isTextEntry, keepsPageMenu, pressedShortcut, shortcutKeys } from "./shortcuts"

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
