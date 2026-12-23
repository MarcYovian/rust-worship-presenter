export type DisplayMode = "Live" | "ClearText" | "BlackScreen" | "Logo";

export type SectionType =
  | "verse"
  | "pre_chorus"
  | "chorus"
  | "bridge"
  | "ending"
  | "other";

export type ScheduleItemType = "song" | "bible" | "announcement";

export interface SlideEntry {
  index: number;
  sectionType: SectionType;
  sectionLabel: string;
  text: string;
  reference?: string | null;
}

export interface ScheduleItemSummary {
  id: string;
  itemType: ScheduleItemType;
  title: string;
  referenceId?: string | null;
  themeId?: string | null;
  slides: SlideEntry[];
}

export interface ScheduleDetail {
  id: string;
  name: string;
  serviceDate?: string | null;
  items: ScheduleItemSummary[];
}

export interface ScheduleListItem {
  id: string;
  name: string;
  serviceDate?: string | null;
  itemCount: number;
  updatedAt: string;
}

export interface SaveScheduleItemInput {
  id?: string | null;
  itemType: ScheduleItemType;
  title: string;
  referenceId?: string | null;
  themeId?: string | null;
  slides: SlideEntry[];
}

export interface SaveScheduleInput {
  id?: string | null;
  name: string;
  serviceDate?: string | null;
  items: SaveScheduleItemInput[];
}

export interface ProjectorStyle {
  backgroundType: "solid" | "image" | "video";
  backgroundColor: string;
  backgroundMedia?: string | null;
  fontFamily: string;
  fontSizePx: number;
  textColor: string;
  textAlign: "left" | "center" | "right";
  textShadow: string;
  paddingPercent: number;
}

export interface ObsLowerThirdStyle {
  fontFamily: string;
  fontSizePx: number;
  textColor: string;
  maxLines: number;
  autoFitLongText: boolean;
  bottomMarginPx: number;
  backdropMode: "none" | "gradient" | "box";
  backdropColor: string;
  backdropRadiusPx: number;
  textShadow: string;
}

export interface Theme {
  id: string;
  name: string;
  isDefault: boolean;
  projectorStyle: ProjectorStyle;
  obsLowerThirdStyle: ObsLowerThirdStyle;
  logoMediaPath?: string | null;
}

export interface SaveThemeInput {
  id?: string | null;
  name: string;
  isDefault?: boolean;
  projectorStyle: ProjectorStyle;
  obsLowerThirdStyle: ObsLowerThirdStyle;
  logoMediaPath?: string | null;
}

export interface SongSection {
  id: string;
  sectionType: SectionType;
  label: string;
  sortOrder: number;
  slides: string[];
}

export interface SongSummary {
  id: string;
  title: string;
  author?: string | null;
  copyright?: string | null;
  defaultThemeId?: string | null;
  snippet?: string | null;
  sectionCount: number;
  updatedAt: string;
}

export interface SongDetail {
  id: string;
  title: string;
  author?: string | null;
  copyright?: string | null;
  defaultThemeId?: string | null;
  sections: SongSection[];
  createdAt: string;
  updatedAt: string;
}

export interface SaveSongSectionInput {
  id?: string | null;
  sectionType: SectionType;
  label: string;
  sortOrder?: number;
  slides: string[];
}

export interface SaveSongInput {
  id?: string | null;
  title: string;
  author?: string | null;
  copyright?: string | null;
  defaultThemeId?: string | null;
  sections: SaveSongSectionInput[];
}

export interface MediaAsset {
  filename: string;
  mediaType: "image" | "video";
  mimeType: string;
  sizeBytes: number;
  urlPath: string;
}

export interface ImportSongsResult {
  importedCount: number;
  songs: SongDetail[];
}

export interface ImportBibleResult {
  translation: string;
  importedCount: number;
}

export interface BibleVerse {
  id: number;
  translation: string;
  bookNumber: number;
  bookName: string;
  chapter: number;
  verse: number;
  text: string;
  reference: string;
}

export interface BibleSearchResult {
  mode: "reference" | "keyword";
  verses: BibleVerse[];
}

export interface MonitorInfo {
  id: string;
  index: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
  platformSession: string;
  warning?: string | null;
}

export interface HotkeyConfig {
  nextSlide: string;
  prevSlide: string;
  clearText: string;
}

export interface HotkeySettingsStatus {
  config: HotkeyConfig;
  platformSession: string;
  supported: boolean;
  registered: boolean;
  warning?: string | null;
}

export interface PresentationState {
  activeScheduleId: string | null;
  activeItemId: string | null;
  activeItemTitle: string;
  activeSectionLabel: string;
  activeSlideIndex: number;
  totalSlides: number;
  currentSlideText: string;
  currentSlideReference: string | null;
  nextSlideText: string | null;
  displayMode: DisplayMode;
  activeThemeId: string;
  lowGpuPreview: boolean;
}

export type ServerEvent =
  | {
      type: "StateSnapshot";
      state: PresentationState;
      activeSchedule: ScheduleDetail | null;
      activeTheme: Theme | null;
    }
  | { type: "PresentationUpdated"; state: PresentationState }
  | { type: "ScheduleUpdated"; schedule: ScheduleDetail }
  | { type: "ThemeUpdated"; theme: Theme }
  | { type: "Error"; code: string; message: string };

export type RemoteCommand =
  | { type: "NextSlide" }
  | { type: "PrevSlide" }
  | { type: "SelectScheduleItem"; itemId: string; slideIndex: number }
  | { type: "SelectSlideIndex"; slideIndex: number }
  | { type: "SetDisplayMode"; mode: DisplayMode };

export interface RemoteConnectionInfo {
  lanUrl: string;
  obsUrl: string;
  stageUrl: string;
  pin: string;
  qrSvg: string;
  connectedRemotes: number;
}
