pub mod commands;
pub mod db;
pub mod error;
pub mod hotkeys;
pub mod importers;
pub mod media;
pub mod server;
pub mod state;

use crate::db::themes_repo;
use crate::hotkeys::{HotkeyConfig, HotkeySettingsStatus};
use crate::server::{AssetResolverFn, ServerState};
use crate::state::presentation::PresentationEngine;
use crate::state::remote_session::RemoteSession;
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::RwLock;

pub const DEFAULT_SERVER_PORT: u16 = 38450;

pub struct AppContext {
    pub pool: SqlitePool,
    pub engine: PresentationEngine,
    pub session: RemoteSession,
    pub media_dir: PathBuf,
    pub server_port: u16,
    pub hotkey_config: Arc<RwLock<HotkeyConfig>>,
    pub hotkey_status: Arc<RwLock<HotkeySettingsStatus>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConnectionInfo {
    pub lan_url: String,
    pub obs_url: String,
    pub stage_url: String,
    pub pin: String,
    pub qr_svg: String,
    pub connected_remotes: usize,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt::try_init();

    let engine = PresentationEngine::new();
    let session = RemoteSession::new();

    let builder_result = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(move |app| {
            let app_data_dir = app.path().app_data_dir()?;
            let db_path = app_data_dir.join("worship.db");
            let media_dir = app_data_dir.join("media");
            std::fs::create_dir_all(&media_dir)?;

            // Deterministically initialize SQLite & load default theme before accepting commands or starting Axum.
            let pool = tauri::async_runtime::block_on(async {
                let pool = db::init_db(&db_path).await?;
                let default_theme = themes_repo::get_default_theme(&pool).await?;
                engine.set_active_theme(default_theme).await;
                Ok::<SqlitePool, crate::error::AppError>(pool)
            })?;

            let initial_hotkey_config = HotkeyConfig::default();
            let initial_hotkey_status =
                hotkeys::apply_hotkeys(app.handle(), engine.clone(), &initial_hotkey_config);

            app.manage(AppContext {
                pool,
                engine: engine.clone(),
                session: session.clone(),
                media_dir: media_dir.clone(),
                server_port: DEFAULT_SERVER_PORT,
                hotkey_config: Arc::new(RwLock::new(initial_hotkey_config)),
                hotkey_status: Arc::new(RwLock::new(initial_hotkey_status)),
            });

            let static_dir = if PathBuf::from("../dist/index.html").exists() {
                PathBuf::from("../dist")
            } else {
                app.path()
                    .resource_dir()
                    .unwrap_or_else(|_| PathBuf::from("../dist"))
            };

            let app_handle = app.handle().clone();
            let embedded_assets: AssetResolverFn = Arc::new(move |rel_path: &str| {
                let resolver = app_handle.asset_resolver();
                resolver
                    .get(rel_path.to_string())
                    .or_else(|| resolver.get(format!("/{}", rel_path)))
                    .map(|asset| (asset.bytes, asset.mime_type))
            });

            let server_state = ServerState {
                engine: engine.clone(),
                session: session.clone(),
                media_dir,
                static_dir,
                embedded_assets: Some(embedded_assets),
            };

            tauri::async_runtime::spawn(async move {
                if let Err(err) =
                    server::start_local_server(DEFAULT_SERVER_PORT, server_state).await
                {
                    tracing::error!("Axum local server error: {}", err);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_songs,
            commands::get_song,
            commands::search_songs_fts,
            commands::save_song,
            commands::delete_song,
            commands::import_songs_file,
            commands::import_songs_content,
            commands::list_schedules,
            commands::get_schedule,
            commands::save_schedule,
            commands::delete_schedule,
            commands::load_schedule,
            commands::list_themes,
            commands::save_theme,
            commands::set_active_theme,
            commands::import_media_asset,
            commands::list_media_assets,
            commands::dispatch_presentation_command,
            commands::present_ad_hoc_item,
            commands::get_presentation_snapshot,
            commands::list_monitors,
            commands::open_projector_window,
            commands::close_projector_window,
            commands::set_low_gpu_preview,
            commands::get_remote_connection_info,
            commands::regenerate_remote_pin,
            commands::search_bible,
            commands::import_bible_file,
            commands::import_bible_content,
            commands::project_bible_verses,
            commands::get_hotkey_settings,
            commands::update_hotkey_settings
        ])
        .run(tauri::generate_context!());

    if let Err(err) = builder_result {
        tracing::error!("Fatal error running Rust Worship Presenter: {}", err);
    }
}
