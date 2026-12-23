import { invoke } from "@tauri-apps/api/core";
import type {
  BibleSearchResult,
  BibleVerse,
  HotkeyConfig,
  HotkeySettingsStatus,
  ImportBibleResult,
  ImportSongsResult,
  MediaAsset,
  MonitorInfo,
  PresentationState,
  RemoteCommand,
  RemoteConnectionInfo,
  SaveScheduleInput,
  SaveSongInput,
  SaveThemeInput,
  ScheduleDetail,
  ScheduleItemSummary,
  ScheduleListItem,
  ServerEvent,
  SongDetail,
  SongSummary,
  Theme,
} from "./types";

// Songs
export async function listSongs(): Promise<SongSummary[]> {
  return invoke<SongSummary[]>("list_songs");
}

export async function getSong(id: string): Promise<SongDetail> {
  return invoke<SongDetail>("get_song", { id });
}

export async function searchSongsFts(query: string, limit?: number): Promise<SongSummary[]> {
  return invoke<SongSummary[]>("search_songs_fts", { query, limit });
}

export async function saveSong(input: SaveSongInput): Promise<SongDetail> {
  return invoke<SongDetail>("save_song", { input });
}

export async function deleteSong(id: string): Promise<void> {
  return invoke<void>("delete_song", { id });
}

export async function importSongsFile(filePath: string): Promise<ImportSongsResult> {
  return invoke<ImportSongsResult>("import_songs_file", { filePath });
}

export async function importSongsContent(
  content: string,
  format: "txt" | "json"
): Promise<ImportSongsResult> {
  return invoke<ImportSongsResult>("import_songs_content", { content, format });
}

// Schedules
export async function listSchedules(): Promise<ScheduleListItem[]> {
  return invoke<ScheduleListItem[]>("list_schedules");
}

export async function getSchedule(id: string): Promise<ScheduleDetail> {
  return invoke<ScheduleDetail>("get_schedule", { id });
}

export async function saveSchedule(input: SaveScheduleInput): Promise<ScheduleDetail> {
  return invoke<ScheduleDetail>("save_schedule", { input });
}

export async function deleteSchedule(id: string): Promise<void> {
  return invoke<void>("delete_schedule", { id });
}

export async function loadSchedule(id: string): Promise<PresentationState> {
  return invoke<PresentationState>("load_schedule", { id });
}

// Themes & Media
export async function listThemes(): Promise<Theme[]> {
  return invoke<Theme[]>("list_themes");
}

export async function saveTheme(input: SaveThemeInput): Promise<Theme> {
  return invoke<Theme>("save_theme", { input });
}

export async function setActiveTheme(themeId: string): Promise<Theme> {
  return invoke<Theme>("set_active_theme", { themeId });
}

export async function importMediaAsset(filePath: string): Promise<MediaAsset> {
  return invoke<MediaAsset>("import_media_asset", { filePath });
}

export async function listMediaAssets(): Promise<MediaAsset[]> {
  return invoke<MediaAsset[]>("list_media_assets");
}

// Presentation & Monitors
export async function dispatchPresentationCommand(
  command: RemoteCommand
): Promise<PresentationState> {
  return invoke<PresentationState>("dispatch_presentation_command", { command });
}

export async function presentAdHocItem(
  item: ScheduleItemSummary,
  slideIndex?: number
): Promise<PresentationState> {
  return invoke<PresentationState>("present_ad_hoc_item", { item, slideIndex });
}

export async function getPresentationSnapshot(): Promise<ServerEvent> {
  return invoke<ServerEvent>("get_presentation_snapshot");
}

export async function listMonitors(): Promise<MonitorInfo[]> {
  return invoke<MonitorInfo[]>("list_monitors");
}

export async function openProjectorWindow(monitorIndex?: number): Promise<void> {
  return invoke<void>("open_projector_window", { monitorIndex });
}

export async function closeProjectorWindow(): Promise<void> {
  return invoke<void>("close_projector_window");
}

export async function setLowGpuPreview(enabled: boolean): Promise<PresentationState> {
  return invoke<PresentationState>("set_low_gpu_preview", { enabled });
}

// Remote
export async function getRemoteConnectionInfo(): Promise<RemoteConnectionInfo> {
  return invoke<RemoteConnectionInfo>("get_remote_connection_info");
}

export async function regenerateRemotePin(): Promise<string> {
  return invoke<string>("regenerate_remote_pin");
}

// Bible
export async function searchBible(query: string, limit?: number): Promise<BibleSearchResult> {
  return invoke<BibleSearchResult>("search_bible", { query, limit });
}

export async function importBibleFile(filePath: string): Promise<ImportBibleResult> {
  return invoke<ImportBibleResult>("import_bible_file", { filePath });
}

export async function importBibleContent(
  content: string,
  format: "json" | "txt"
): Promise<ImportBibleResult> {
  return invoke<ImportBibleResult>("import_bible_content", { content, format });
}

export async function projectBibleVerses(
  verses: BibleVerse[],
  slideIndex?: number
): Promise<PresentationState> {
  return invoke<PresentationState>("project_bible_verses", { verses, slideIndex });
}

// Hotkeys
export async function getHotkeySettings(): Promise<HotkeySettingsStatus> {
  return invoke<HotkeySettingsStatus>("get_hotkey_settings");
}

export async function updateHotkeySettings(config: HotkeyConfig): Promise<HotkeySettingsStatus> {
  return invoke<HotkeySettingsStatus>("update_hotkey_settings", { config });
}
