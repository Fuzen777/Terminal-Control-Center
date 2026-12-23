import { describe, expect, it } from "vitest"
import { hexToHsv, hsvToHex, parseHexColor } from "./color"

describe("parseHexColor", () => {
  it("accepts #rrggbb and rrggbb in any case", () => {
    expect(parseHexColor(" #A1B2C3 ")).toBe("#a1b2c3")
    expect(parseHexColor("155DFC")).toBe("#155dfc")
  })

  it("rejects invalid values", () => {
    expect(parseHexColor("#123")).toBeNull()
    expect(parseHexColor("#12345")).toBeNull()
    expect(parseHexColor("#zzzzzz")).toBeNull()
    expect(parseHexColor("red")).toBeNull()
  })
})

describe("hexToHsv / hsvToHex", () => {
  it.each(["#ff0000", "#00ff00", "#0000ff", "#000000", "#ffffff", "#808080", "#155dfc", "#e05522"])(
    "round-trips %s",
    (hex) => {
      expect(hsvToHex(hexToHsv(hex))).toBe(hex)
    },
  )

  it("clamps saturation and value bounds", () => {
    expect(hsvToHex({ h: 0, s: 2, v: 2 })).toBe("#ff0000")
    expect(hsvToHex({ h: 120, s: -1, v: 0 })).toBe("#000000")
    expect(hsvToHex({ h: 360, s: 1, v: 1 })).toBe("#ff0000")
  })
})
