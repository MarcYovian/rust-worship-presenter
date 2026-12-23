import { describe, expect, it } from "vitest";
import { formatLowerThirdText, MIN_OBS_FONT_SIZE_PX } from "./lowerThirdFormatter";

describe("formatLowerThirdText", () => {
  it("handles empty or whitespace-only text cleanly", () => {
    const res = formatLowerThirdText({
      text: "   \n  \n ",
      fontSizePx: 40,
      maxLines: 2,
      autoFitLongText: true,
    });

    expect(res.lines).toEqual([]);
    expect(res.fontSizePx).toBe(40);
    expect(res.wasAutoFitted).toBe(false);
    expect(res.overflowed).toBe(false);
  });

  it("keeps short two-line lyrics at full configured font size", () => {
    const res = formatLowerThirdText({
      text: "Besar setia-Mu, ya Tuhan Bapaku\nTiada bayang perubahan pada-Mu",
      fontSizePx: 40,
      maxLines: 2,
      autoFitLongText: true,
    });

    expect(res.lines).toEqual([
      "Besar setia-Mu, ya Tuhan Bapaku",
      "Tiada bayang perubahan pada-Mu",
    ]);
    expect(res.fontSizePx).toBe(40);
    expect(res.wasAutoFitted).toBe(false);
    expect(res.overflowed).toBe(false);
  });

  it("progressively shrinks font size for long lyrics/scripture without dropping below 24px", () => {
    const longVerse =
      "Karena begitu besar kasih Allah akan dunia ini, sehingga Ia telah mengaruniakan Anak-Nya yang tunggal, supaya setiap orang yang percaya kepada-Nya tidak binasa, melainkan beroleh hidup yang kekal.";

    const res = formatLowerThirdText({
      text: longVerse,
      fontSizePx: 40,
      maxLines: 2,
      autoFitLongText: true,
      containerWidthPx: 1400,
    });

    expect(res.lines.length).toBeLessThanOrEqual(2);
    expect(res.fontSizePx).toBeLessThan(40);
    expect(res.fontSizePx).toBeGreaterThanOrEqual(MIN_OBS_FONT_SIZE_PX);
    expect(res.wasAutoFitted).toBe(true);
    expect(res.overflowed).toBe(false);
  });

  it("clamps at 24px floor and respects maxLines for huge Bible passages so faces stay uncovered", () => {
    const hugePassage = Array.from({ length: 14 })
      .map(() => "Tuhan adalah gembalaku, takkan kekurangan aku; Ia membaringkan aku di padang yang berumput hijau.")
      .join(" ");

    const res = formatLowerThirdText({
      text: hugePassage,
      fontSizePx: 44,
      maxLines: 2,
      autoFitLongText: true,
      containerWidthPx: 1600,
    });

    expect(res.fontSizePx).toBe(MIN_OBS_FONT_SIZE_PX);
    expect(res.lines.length).toBe(2);
    expect(res.lines[1].endsWith("…")).toBe(true);
    expect(res.wasAutoFitted).toBe(true);
    expect(res.overflowed).toBe(true);
  });

  it("does not shrink font when autoFitLongText is false", () => {
    const res = formatLowerThirdText({
      text: "Baris pertama sangat jelas\nBaris kedua tetap tampil\nBaris ketiga melebihi batas",
      fontSizePx: 40,
      maxLines: 2,
      autoFitLongText: false,
    });

    expect(res.fontSizePx).toBe(40);
    expect(res.lines).toHaveLength(2);
    expect(res.wasAutoFitted).toBe(false);
    expect(res.overflowed).toBe(true);
  });
});
