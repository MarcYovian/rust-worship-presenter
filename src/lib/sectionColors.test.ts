import { describe, expect, it } from "vitest";
import { getSectionColor, normalizeSectionKey, SECTION_COLORS } from "./sectionColors";

describe("sectionColors (DESIGN.md v1.1.0 Section 2.3)", () => {
  it("maps exact hex colors and 15% alpha badge backgrounds", () => {
    expect(SECTION_COLORS.verse.hex).toBe("#60A5FA");
    expect(SECTION_COLORS.verse.badgeBg).toBe("rgba(96, 165, 250, 0.15)");

    expect(SECTION_COLORS.pre_chorus.hex).toBe("#22D3EE");
    expect(SECTION_COLORS.pre_chorus.badgeBg).toBe("rgba(34, 211, 238, 0.15)");

    expect(SECTION_COLORS.chorus.hex).toBe("#34D399");
    expect(SECTION_COLORS.chorus.badgeBg).toBe("rgba(52, 211, 153, 0.15)");

    expect(SECTION_COLORS.bridge.hex).toBe("#C084FC");
    expect(SECTION_COLORS.bridge.badgeBg).toBe("rgba(192, 132, 252, 0.15)");

    expect(SECTION_COLORS.ending.hex).toBe("#FB7185");
    expect(SECTION_COLORS.ending.badgeBg).toBe("rgba(251, 113, 133, 0.15)");

    expect(SECTION_COLORS.other.hex).toBe("#FBBF24");
    expect(SECTION_COLORS.other.badgeBg).toBe("rgba(251, 191, 36, 0.15)");
  });

  it("normalizes section types, labels, and bible/announcement item types", () => {
    expect(normalizeSectionKey("verse")).toBe("verse");
    expect(normalizeSectionKey("pre-chorus")).toBe("pre_chorus");
    expect(normalizeSectionKey("other", "Pre-Chorus 1")).toBe("pre_chorus");
    expect(normalizeSectionKey("other", "Reff")).toBe("chorus");
    expect(normalizeSectionKey("other", "Bridge")).toBe("bridge");
    expect(normalizeSectionKey("other", "Outro")).toBe("ending");
    expect(normalizeSectionKey("verse", "Yohanes 3:16", "bible")).toBe("other");
    expect(getSectionColor("chorus").hex).toBe("#34D399");
    expect(getSectionColor(undefined, "Pengumuman", "announcement").hex).toBe("#FBBF24");
  });
});
