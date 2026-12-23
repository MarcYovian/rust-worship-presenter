pub mod window_manager;

use crate::commands::window_manager::MonitorInfo;
use crate::db::bible_repo::{self, BibleSearchResult, BibleVerse};
use crate::db::schedules_repo::{self, SaveScheduleInput, ScheduleListItem};
use crate::db::songs_repo::{self, SaveSongInput, SongDetail, SongSummary};
use crate::db::themes_repo::{self, SaveThemeInput};
use crate::hotkeys::{self, HotkeyConfig, HotkeySettingsStatus};
use crate::importers::bible_importer::{self, ImportBibleResult};
use crate::importers::songs_importer::{self, ImportSongsResult};
use crate::media::{self, MediaAsset};
use crate::state::presentation::{
    PresentationState, RemoteCommand, ScheduleDetail, ScheduleItemSummary, ServerEvent, Theme,
};
use crate::{AppContext, RemoteConnectionInfo};
use qrcode::render::svg;
use qrcode::QrCode;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn list_songs(ctx: State<'_, AppContext>) -> Result<Vec<SongSummary>, String> {
    songs_repo::list_songs(&ctx.pool, None)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_song(ctx: State<'_, AppContext>, id: String) -> Result<SongDetail, String> {
    songs_repo::get_song(&ctx.pool, &id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn search_songs_fts(
    ctx: State<'_, AppContext>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SongSummary>, String> {
    songs_repo::search_songs_fts(&ctx.pool, &query, limit)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn save_song(
    ctx: State<'_, AppContext>,
    input: SaveSongInput,
) -> Result<SongDetail, String> {
    songs_repo::save_song(&ctx.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn delete_song(ctx: State<'_, AppContext>, id: String) -> Result<(), String> {
    songs_repo::delete_song(&ctx.pool, &id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn import_songs_file(
    ctx: State<'_, AppContext>,
    file_path: String,
) -> Result<ImportSongsResult, String> {
    let path = PathBuf::from(file_path);
    songs_importer::import_songs_file(&ctx.pool, &path)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn import_songs_content(
    ctx: State<'_, AppContext>,
    content: String,
    format: String,
) -> Result<ImportSongsResult, String> {
    songs_importer::import_songs_content(&ctx.pool, &content, &format)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn list_schedules(ctx: State<'_, AppContext>) -> Result<Vec<ScheduleListItem>, String> {
    schedules_repo::list_schedules(&ctx.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_schedule(
    ctx: State<'_, AppContext>,
    id: String,
) -> Result<ScheduleDetail, String> {
    schedules_repo::get_schedule(&ctx.pool, &id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn save_schedule(
    ctx: State<'_, AppContext>,
    input: SaveScheduleInput,
) -> Result<ScheduleDetail, String> {
    let saved = schedules_repo::save_schedule(&ctx.pool, input)
        .await
        .map_err(|e| e.to_string())?;

    // If this schedule is currently loaded, refresh active schedule in engine
    let current = ctx.engine.current_state().await;
    if current.active_schedule_id.as_deref() == Some(saved.id.as_str()) {
        ctx.engine.load_schedule(saved.clone()).await;
    }

    Ok(saved)
}

#[tauri::command]
pub async fn delete_schedule(ctx: State<'_, AppContext>, id: String) -> Result<(), String> {
    schedules_repo::delete_schedule(&ctx.pool, &id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn load_schedule(
    ctx: State<'_, AppContext>,
    id: String,
) -> Result<PresentationState, String> {
    let detail = schedules_repo::get_schedule(&ctx.pool, &id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(ctx.engine.load_schedule(detail).await)
}

#[tauri::command]
pub async fn list_themes(ctx: State<'_, AppContext>) -> Result<Vec<Theme>, String> {
    themes_repo::list_themes(&ctx.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn save_theme(
    ctx: State<'_, AppContext>,
    input: SaveThemeInput,
) -> Result<Theme, String> {
    let saved = themes_repo::save_theme(&ctx.pool, input)
        .await
        .map_err(|e| e.to_string())?;

    // Broadcast immediately if updating the currently active theme (or default theme)
    let current = ctx.engine.current_state().await;
    if current.active_theme_id == saved.id || saved.is_default {
        ctx.engine.set_active_theme(saved.clone()).await;
    }

    Ok(saved)
}

#[tauri::command]
pub async fn set_active_theme(
    ctx: State<'_, AppContext>,
    theme_id: String,
) -> Result<Theme, String> {
    let theme = themes_repo::get_theme(&ctx.pool, &theme_id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(ctx.engine.set_active_theme(theme).await)
}

#[tauri::command]
pub async fn import_media_asset(
    ctx: State<'_, AppContext>,
    file_path: String,
) -> Result<MediaAsset, String> {
    let source = PathBuf::from(file_path);
    media::import_media_asset(&ctx.media_dir, &source)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn list_media_assets(ctx: State<'_, AppContext>) -> Result<Vec<MediaAsset>, String> {
    media::list_media_assets(&ctx.media_dir)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn dispatch_presentation_command(
    ctx: State<'_, AppContext>,
    command: RemoteCommand,
) -> Result<PresentationState, String> {
    Ok(ctx.engine.dispatch(command).await)
}

#[tauri::command]
pub async fn present_ad_hoc_item(
    ctx: State<'_, AppContext>,
    item: ScheduleItemSummary,
    slide_index: Option<usize>,
) -> Result<PresentationState, String> {
    Ok(ctx
        .engine
        .present_ad_hoc_item(item, slide_index.unwrap_or(0))
        .await)
}

#[tauri::command]
pub async fn get_presentation_snapshot(ctx: State<'_, AppContext>) -> Result<ServerEvent, String> {
    Ok(ctx.engine.snapshot().await)
}

#[tauri::command]
pub async fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    window_manager::list_monitors(&app).map_err(Into::into)
}

#[tauri::command]
pub async fn open_projector_window(
    app: AppHandle,
    monitor_index: Option<usize>,
) -> Result<(), String> {
    window_manager::open_projector_window(&app, monitor_index).map_err(Into::into)
}

#[tauri::command]
pub async fn close_projector_window(app: AppHandle) -> Result<(), String> {
    window_manager::close_projector_window(&app).map_err(Into::into)
}

#[tauri::command]
pub async fn set_low_gpu_preview(
    ctx: State<'_, AppContext>,
    enabled: bool,
) -> Result<PresentationState, String> {
    Ok(ctx.engine.set_low_gpu_preview(enabled).await)
}

#[tauri::command]
pub async fn get_remote_connection_info(
    ctx: State<'_, AppContext>,
) -> Result<RemoteConnectionInfo, String> {
    let ip = local_ip_address::local_ip()
        .map(|addr| addr.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());
    let lan_url = format!("http://{}:{}/remote", ip, ctx.server_port);
    let obs_url = format!("http://localhost:{}/obs", ctx.server_port);
    let stage_url = format!("http://{}:{}/stage", ip, ctx.server_port);
    let pin = ctx.session.current_pin().await;
    let connected_remotes = ctx.session.active_connection_count();

    let qr_svg = QrCode::new(lan_url.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(180, 180)
                .dark_color(svg::Color("#f8fafc"))
                .light_color(svg::Color("#121722"))
                .build()
        })
        .unwrap_or_default();

    Ok(RemoteConnectionInfo {
        lan_url,
        obs_url,
        stage_url,
        pin,
        qr_svg,
        connected_remotes,
    })
}

#[tauri::command]
pub async fn regenerate_remote_pin(ctx: State<'_, AppContext>) -> Result<String, String> {
    Ok(ctx.session.regenerate_pin().await)
}

#[tauri::command]
pub async fn search_bible(
    ctx: State<'_, AppContext>,
    query: String,
    limit: Option<usize>,
) -> Result<BibleSearchResult, String> {
    bible_repo::search_bible(&ctx.pool, &query, limit)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn import_bible_file(
    ctx: State<'_, AppContext>,
    file_path: String,
) -> Result<ImportBibleResult, String> {
    let path = PathBuf::from(file_path);
    bible_importer::import_bible_file(&ctx.pool, &path)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn import_bible_content(
    ctx: State<'_, AppContext>,
    content: String,
    format: String,
) -> Result<ImportBibleResult, String> {
    bible_importer::import_bible_content(&ctx.pool, &content, &format)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn project_bible_verses(
    ctx: State<'_, AppContext>,
    verses: Vec<BibleVerse>,
    slide_index: Option<usize>,
) -> Result<PresentationState, String> {
    if verses.is_empty() {
        return Err("At least one Bible verse is required to project".to_string());
    }
    let item = bible_repo::verses_to_schedule_item(&verses);
    Ok(ctx
        .engine
        .present_ad_hoc_item(item, slide_index.unwrap_or(0))
        .await)
}

#[tauri::command]
pub async fn get_hotkey_settings(
    ctx: State<'_, AppContext>,
) -> Result<HotkeySettingsStatus, String> {
    Ok(ctx.hotkey_status.read().await.clone())
}

#[tauri::command]
pub async fn update_hotkey_settings(
    app: AppHandle,
    ctx: State<'_, AppContext>,
    config: HotkeyConfig,
) -> Result<HotkeySettingsStatus, String> {
    let status = hotkeys::apply_hotkeys(&app, ctx.engine.clone(), &config);
    {
        let mut cfg_guard = ctx.hotkey_config.write().await;
        *cfg_guard = status.config.clone();
    }
    {
        let mut status_guard = ctx.hotkey_status.write().await;
        *status_guard = status.clone();
    }
    Ok(status)
}
