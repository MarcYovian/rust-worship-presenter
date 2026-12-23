export const MIN_OBS_FONT_SIZE_PX = 24;
export const DEFAULT_OBS_MAX_LINES = 2;
export const DEFAULT_OBS_CONTAINER_WIDTH_PX = 1728; // 90% of 1920px safe area (5% left/right)

export interface LowerThirdFormatOptions {
  text: string;
  fontSizePx: number;
  maxLines: number;
  autoFitLongText: boolean;
  containerWidthPx?: number;
  minFontSizePx?: number;
}

export interface LowerThirdFormatResult {
  lines: string[];
  fontSizePx: number;
  wasAutoFitted: boolean;
  overflowed: boolean;
}

function estimateCharsPerLine(containerWidthPx: number, fontSizePx: number): number {
  // Bold Plus Jakarta Sans averages ~0.56em advance width per character.
  return Math.max(12, Math.floor(containerWidthPx / (fontSizePx * 0.56)));
}

function wrapSingleLine(text: string, maxChars: number): string[] {
  const clean = text.replace(/\s+/g, " ").trim();
  if (!clean) return [];
  if (clean.length <= maxChars) return [clean];

  const words = clean.split(" ");
  const result: string[] = [];
  let current = "";

  for (const word of words) {
    if (!current) {
      if (word.length <= maxChars) {
        current = word;
      } else {
        // Split extraordinarily long unbroken words safely.
        let rest = word;
        while (rest.length > maxChars) {
          result.push(rest.slice(0, maxChars));
          rest = rest.slice(maxChars);
        }
        current = rest;
      }
      continue;
    }

    const candidate = `${current} ${word}`;
    if (candidate.length <= maxChars) {
      current = candidate;
    } else {
      result.push(current);
      if (word.length <= maxChars) {
        current = word;
      } else {
        let rest = word;
        while (rest.length > maxChars) {
          result.push(rest.slice(0, maxChars));
          rest = rest.slice(maxChars);
        }
        current = rest;
      }
    }
  }

  if (current) {
    result.push(current);
  }
  return result;
}

function wrapParagraphs(paragraphs: string[], maxChars: number): string[] {
  const out: string[] = [];
  for (const paragraph of paragraphs) {
    out.push(...wrapSingleLine(paragraph, maxChars));
  }
  return out;
}

function clampLinesWithEllipsis(lines: string[], maxLines: number, maxChars: number): string[] {
  if (lines.length <= maxLines) return lines;
  const kept = lines.slice(0, maxLines);
  const lastIndex = maxLines - 1;
  const lastLine = kept[lastIndex] ?? "";
  const ellipsis = "…";
  const maxBodyLen = Math.max(1, maxChars - ellipsis.length);
  const trimmed =
    lastLine.length >= maxBodyLen
      ? lastLine.slice(0, maxBodyLen).replace(/\s+\S*$/, "").trimEnd() || lastLine.slice(0, maxBodyLen)
      : lastLine.trimEnd();
  kept[lastIndex] = `${trimmed}${ellipsis}`;
  return kept;
}

/**
 * Pure OBS lower-third line wrapper and progressive auto-fit calculator.
 * Ensures lyrics and scripture respect `maxLines` and progressively shrink down
 * to `MIN_OBS_FONT_SIZE_PX` (24px) so text never covers camera faces in OBS.
 */
export function formatLowerThirdText(options: LowerThirdFormatOptions): LowerThirdFormatResult {
  const rawBaseFont = Number.isFinite(options.fontSizePx) ? Math.round(options.fontSizePx) : 40;
  const baseFontSize = Math.max(12, rawBaseFont);
  const maxLines = Math.max(1, Math.floor(options.maxLines || DEFAULT_OBS_MAX_LINES));
  const containerWidthPx = Math.max(320, options.containerWidthPx ?? DEFAULT_OBS_CONTAINER_WIDTH_PX);
  const minFontSize = Math.min(
    baseFontSize,
    Math.max(12, Math.round(options.minFontSizePx ?? MIN_OBS_FONT_SIZE_PX))
  );

  const paragraphs = options.text
    .replace(/\r\n?/g, "\n")
    .split("\n")
    .map((line) => line.replace(/\s+/g, " ").trim())
    .filter((line) => line.length > 0);

  if (paragraphs.length === 0) {
    return {
      lines: [],
      fontSizePx: baseFontSize,
      wasAutoFitted: false,
      overflowed: false,
    };
  }

  const baseChars = estimateCharsPerLine(containerWidthPx, baseFontSize);
  const baseWrapped = wrapParagraphs(paragraphs, baseChars);

  if (baseWrapped.length <= maxLines) {
    return {
      lines: baseWrapped,
      fontSizePx: baseFontSize,
      wasAutoFitted: false,
      overflowed: false,
    };
  }

  if (!options.autoFitLongText) {
    return {
      lines: clampLinesWithEllipsis(baseWrapped, maxLines, baseChars),
      fontSizePx: baseFontSize,
      wasAutoFitted: false,
      overflowed: true,
    };
  }

  const joinedText = paragraphs.join(" ");

  // Step down in 2px increments from baseFontSize down to minFontSize (default 24px).
  for (let size = baseFontSize; size >= minFontSize; size -= 2) {
    const chars = estimateCharsPerLine(containerWidthPx, size);

    const explicitWrapped = wrapParagraphs(paragraphs, chars);
    if (explicitWrapped.length <= maxLines) {
      return {
        lines: explicitWrapped,
        fontSizePx: size,
        wasAutoFitted: size < baseFontSize,
        overflowed: false,
      };
    }

    const reflowed = wrapSingleLine(joinedText, chars);
    if (reflowed.length <= maxLines) {
      return {
        lines: reflowed,
        fontSizePx: size,
        wasAutoFitted: true,
        overflowed: false,
      };
    }

    if (size - 2 < minFontSize && size !== minFontSize) {
      // Ensure we always evaluate the exact minFontSize floor before finishing.
      const floorChars = estimateCharsPerLine(containerWidthPx, minFontSize);
      const floorExplicit = wrapParagraphs(paragraphs, floorChars);
      if (floorExplicit.length <= maxLines) {
        return {
          lines: floorExplicit,
          fontSizePx: minFontSize,
          wasAutoFitted: true,
          overflowed: false,
        };
      }
      const floorReflowed = wrapSingleLine(joinedText, floorChars);
      if (floorReflowed.length <= maxLines) {
        return {
          lines: floorReflowed,
          fontSizePx: minFontSize,
          wasAutoFitted: true,
          overflowed: false,
        };
      }
    }
  }

  // Even at minimum readable font size (24px), text exceeds maxLines.
  const minChars = estimateCharsPerLine(containerWidthPx, minFontSize);
  const minWrapped = wrapSingleLine(joinedText, minChars);
  return {
    lines: clampLinesWithEllipsis(minWrapped, maxLines, minChars),
    fontSizePx: minFontSize,
    wasAutoFitted: true,
    overflowed: minWrapped.length > maxLines,
  };
}
