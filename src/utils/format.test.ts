import { describe, expect, it } from "vitest";
import { formatPlaytime, hueFor, initials } from "./format";

describe("formatPlaytime", () => {
  it("handles never played and sub-minute sessions", () => {
    expect(formatPlaytime(0)).toBe("Never played");
    expect(formatPlaytime(30)).toBe("<1 min");
  });
  it("formats minutes and hours", () => {
    expect(formatPlaytime(600)).toBe("10 min");
    expect(formatPlaytime(5400)).toBe("1.5 h");
    expect(formatPlaytime(3600 * 42)).toBe("42 h");
  });
});

describe("cover fallbacks", () => {
  it("builds initials", () => {
    expect(initials("Elden Ring")).toBe("ER");
    expect(initials("DOOM")).toBe("DO");
    expect(initials("!!!")).toBe("?");
  });
  it("is deterministic", () => {
    expect(hueFor("Portal")).toBe(hueFor("Portal"));
    expect(hueFor("Portal")).toBeLessThan(360);
  });
});
