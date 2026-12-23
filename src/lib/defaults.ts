import type {
  BibleVerse,
  HotkeyConfig,
  ObsLowerThirdStyle,
  PresentationState,
  ProjectorStyle,
  ScheduleItemSummary,
  SectionType,
  SlideEntry,
  SongDetail,
  Theme,
} from "./types";

export const DEFAULT_PROJECTOR_STYLE: ProjectorStyle = {
  backgroundType: "solid",
  backgroundColor: "#0b0e14",
  backgroundMedia: null,
  fontFamily: "Plus Jakarta Sans",
  fontSizePx: 64,
  textColor: "#ffffff",
  textAlign: "center",
  textShadow: "0 4px 16px rgba(0,0,0,0.75)",
  paddingPercent: 8,
};

export const DEFAULT_OBS_STYLE: ObsLowerThirdStyle = {
  fontFamily: "Plus Jakarta Sans",
  fontSizePx: 40,
  textColor: "#ffffff",
  maxLines: 2,
  autoFitLongText: true,
  bottomMarginPx: 48,
  backdropMode: "none",
  backdropColor: "rgba(11,14,20,0.55)",
  backdropRadiusPx: 12,
  textShadow: "0 2px 8px rgba(0,0,0,0.9)",
};

export const DEFAULT_THEME: Theme = {
  id: "theme_default",
  name: "Default Worship Dark",
  isDefault: true,
  projectorStyle: { ...DEFAULT_PROJECTOR_STYLE },
  obsLowerThirdStyle: { ...DEFAULT_OBS_STYLE },
  logoMediaPath: null,
};

export const DEFAULT_PRESENTATION_STATE: PresentationState = {
  activeScheduleId: null,
  activeItemId: null,
  activeItemTitle: "",
  activeSectionLabel: "",
  activeSlideIndex: 0,
  totalSlides: 0,
  currentSlideText: "",
  currentSlideReference: null,
  nextSlideText: null,
  displayMode: "Live",
  activeThemeId: "theme_default",
  lowGpuPreview: false,
};

export const DEFAULT_HOTKEY_CONFIG: HotkeyConfig = {
  nextSlide: "Ctrl+Alt+Right",
  prevSlide: "Ctrl+Alt+Left",
  clearText: "Ctrl+Alt+C",
};

export interface SectionJumpGroup {
  key: string;
  label: string;
  sectionType: SectionType;
  firstSlideIndex: number;
  slideCount: number;
}

export function extractSectionJumps(slides: SlideEntry[]): SectionJumpGroup[] {
  const groups: SectionJumpGroup[] = [];
  for (let i = 0; i < slides.length; i++) {
    const slide = slides[i];
    const label = slide.sectionLabel?.trim() || "Slide";
    const last = groups[groups.length - 1];
    if (last && last.label === label && last.sectionType === slide.sectionType) {
      last.slideCount += 1;
    } else {
      groups.push({
        key: `${label}-${i}`,
        label,
        sectionType: slide.sectionType,
        firstSlideIndex: i,
        slideCount: 1,
      });
    }
  }
  return groups;
}

export function songDetailToScheduleItem(
  song: SongDetail,
  itemId?: string
): ScheduleItemSummary {
  const slides: SlideEntry[] = [];
  const sortedSections = [...song.sections].sort((a, b) => a.sortOrder - b.sortOrder);
  let idx = 0;
  for (const section of sortedSections) {
    for (const rawText of section.slides) {
      const text = rawText.trim();
      if (!text) continue;
      slides.push({
        index: idx++,
        sectionType: section.sectionType,
        sectionLabel: section.label,
        text,
        reference: null,
      });
    }
  }

  return {
    id: itemId ?? `song-${song.id}-${Date.now()}`,
    itemType: "song",
    title: song.title,
    referenceId: song.id,
    themeId: song.defaultThemeId ?? null,
    slides,
  };
}

export function bibleVersesToScheduleItem(
  verses: BibleVerse[],
  itemId?: string
): ScheduleItemSummary {
  const first = verses[0];
  const last = verses[verses.length - 1];
  const title =
    verses.length === 0
      ? "Alkitab"
      : verses.length === 1
        ? first.reference
        : first.bookName === last.bookName && first.chapter === last.chapter
          ? `${first.bookName} ${first.chapter}:${first.verse}-${last.verse}`
          : `${first.reference} - ${last.reference}`;

  const slides: SlideEntry[] = verses.map((v, i) => ({
    index: i,
    sectionType: "other",
    sectionLabel: v.reference,
    text: v.text,
    reference: `${v.reference} (${v.translation})`,
  }));

  return {
    id: itemId ?? `bible-${Date.now()}`,
    itemType: "bible",
    title,
    referenceId: first ? `${first.bookName}:${first.chapter}:${first.verse}` : null,
    themeId: null,
    slides,
  };
}

export function createAnnouncementItem(
  title: string,
  slideTexts: string[],
  itemId?: string
): ScheduleItemSummary {
  const cleanSlides = slideTexts
    .map((s) => s.trim())
    .filter((s) => s.length > 0);

  const slides: SlideEntry[] = (cleanSlides.length > 0 ? cleanSlides : [title]).map((text, i) => ({
    index: i,
    sectionType: "other",
    sectionLabel: cleanSlides.length > 1 ? `Pengumuman ${i + 1}` : "Pengumuman",
    text,
    reference: null,
  }));

  return {
    id: itemId ?? `ann-${Date.now()}`,
    itemType: "announcement",
    title: title.trim() || "Pengumuman",
    referenceId: null,
    themeId: null,
    slides,
  };
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
