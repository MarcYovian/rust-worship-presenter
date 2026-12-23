export type SectionColorKey =
  | "verse"
  | "pre_chorus"
  | "chorus"
  | "bridge"
  | "ending"
  | "other";

export interface SectionColorToken {
  key: SectionColorKey;
  displayName: string;
  hex: string;
  badgeBg: string;
  borderColor: string;
}

/**
 * Exact section color palette from DESIGN.md v1.1.0 Section 2.3.
 */
export const SECTION_COLORS: Record<SectionColorKey, SectionColorToken> = {
  verse: {
    key: "verse",
    displayName: "Verse",
    hex: "#60A5FA",
    badgeBg: "rgba(96, 165, 250, 0.15)",
    borderColor: "rgba(96, 165, 250, 0.4)",
  },
  pre_chorus: {
    key: "pre_chorus",
    displayName: "Pre-Chorus",
    hex: "#22D3EE",
    badgeBg: "rgba(34, 211, 238, 0.15)",
    borderColor: "rgba(34, 211, 238, 0.4)",
  },
  chorus: {
    key: "chorus",
    displayName: "Chorus",
    hex: "#34D399",
    badgeBg: "rgba(52, 211, 153, 0.15)",
    borderColor: "rgba(52, 211, 153, 0.4)",
  },
  bridge: {
    key: "bridge",
    displayName: "Bridge",
    hex: "#C084FC",
    badgeBg: "rgba(192, 132, 252, 0.15)",
    borderColor: "rgba(192, 132, 252, 0.4)",
  },
  ending: {
    key: "ending",
    displayName: "Ending",
    hex: "#FB7185",
    badgeBg: "rgba(251, 113, 133, 0.15)",
    borderColor: "rgba(251, 113, 133, 0.4)",
  },
  other: {
    key: "other",
    displayName: "Alkitab / Info",
    hex: "#FBBF24",
    badgeBg: "rgba(251, 191, 36, 0.15)",
    borderColor: "rgba(251, 191, 36, 0.4)",
  },
};

export function normalizeSectionKey(
  sectionType?: string | null,
  sectionLabel?: string | null,
  itemType?: string | null
): SectionColorKey {
  const normalizedItem = (itemType ?? "").trim().toLowerCase();
  if (normalizedItem === "bible" || normalizedItem === "announcement") {
    return "other";
  }

  const rawType = (sectionType ?? "").trim().toLowerCase().replace(/[\s-]+/g, "_");
  if (rawType === "verse" || rawType === "bait") return "verse";
  if (rawType === "pre_chorus" || rawType === "prechorus") return "pre_chorus";
  if (rawType === "chorus" || rawType === "reff" || rawType === "refrain") return "chorus";
  if (rawType === "bridge") return "bridge";
  if (rawType === "ending" || rawType === "outro" || rawType === "tag" || rawType === "coda") {
    return "ending";
  }
  if (rawType === "bible" || rawType === "scripture" || rawType === "announcement") {
    return "other";
  }

  const rawLabel = (sectionLabel ?? "").trim().toLowerCase();
  if (rawLabel.includes("pre-chorus") || rawLabel.includes("pre chorus") || rawLabel.includes("prechorus")) {
    return "pre_chorus";
  }
  if (rawLabel.includes("chorus") || rawLabel.includes("reff") || rawLabel.includes("refrain")) {
    return "chorus";
  }
  if (rawLabel.includes("bridge")) return "bridge";
  if (rawLabel.includes("ending") || rawLabel.includes("outro") || rawLabel.includes("coda")) {
    return "ending";
  }
  if (rawLabel.includes("verse") || rawLabel.includes("bait")) return "verse";

  return "other";
}

export function getSectionColor(
  sectionType?: string | null,
  sectionLabel?: string | null,
  itemType?: string | null
): SectionColorToken {
  return SECTION_COLORS[normalizeSectionKey(sectionType, sectionLabel, itemType)];
}
