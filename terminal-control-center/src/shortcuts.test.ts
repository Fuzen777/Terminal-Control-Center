import { describe, expect, it } from "vitest"
import { isTextEntry, keepsPageMenu } from "./shortcuts"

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
