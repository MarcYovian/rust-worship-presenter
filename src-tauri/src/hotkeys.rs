use crate::commands::window_manager::detect_platform_session;
use crate::state::presentation::{DisplayMode, PresentationEngine, RemoteCommand};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyConfig {
    pub next_slide: String,
    pub prev_slide: String,
    pub clear_text: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            next_slide: "Ctrl+Alt+Right".to_string(),
            prev_slide: "Ctrl+Alt+Left".to_string(),
            clear_text: "Ctrl+Alt+C".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeySettingsStatus {
    pub config: HotkeyConfig,
    pub platform_session: String,
    pub supported: bool,
    pub registered: bool,
    pub warning: Option<String>,
}

fn parse_shortcut(label: &str, raw: &str) -> Result<Shortcut, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("Shortcut for '{}' cannot be empty", label));
    }
    Shortcut::from_str(trimmed)
        .map_err(|e| format!("Invalid shortcut '{}' for {}: {}", trimmed, label, e))
}

/// Registers global shortcuts (`NextSlide`, `PrevSlide`, `ClearText`) via
/// `tauri-plugin-global-shortcut` with graceful Linux Wayland detection.
pub fn apply_hotkeys(
    app: &AppHandle,
    engine: PresentationEngine,
    config: &HotkeyConfig,
) -> HotkeySettingsStatus {
    let platform_session = detect_platform_session().to_string();

    if platform_session == "wayland" {
        return HotkeySettingsStatus {
            config: config.clone(),
            platform_session,
            supported: false,
            registered: false,
            warning: Some(
                "Pintasan keyboard global dibatasi oleh sesi Linux Wayland. Gunakan sesi Linux X11 (Xorg) atau Windows 10/11 agar shortcut tetap aktif saat fokus di OBS Studio."
                    .to_string(),
            ),
        };
    }

    let next_sc = match parse_shortcut("nextSlide", &config.next_slide) {
        Ok(sc) => sc,
        Err(msg) => {
            return HotkeySettingsStatus {
                config: config.clone(),
                platform_session,
                supported: true,
                registered: false,
                warning: Some(msg),
            };
        }
    };
    let prev_sc = match parse_shortcut("prevSlide", &config.prev_slide) {
        Ok(sc) => sc,
        Err(msg) => {
            return HotkeySettingsStatus {
                config: config.clone(),
                platform_session,
                supported: true,
                registered: false,
                warning: Some(msg),
            };
        }
    };
    let clear_sc = match parse_shortcut("clearText", &config.clear_text) {
        Ok(sc) => sc,
        Err(msg) => {
            return HotkeySettingsStatus {
                config: config.clone(),
                platform_session,
                supported: true,
                registered: false,
                warning: Some(msg),
            };
        }
    };

    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let register_one = |shortcut: Shortcut, cmd: RemoteCommand| -> Result<(), String> {
        let eng = engine.clone();
        gs.on_shortcut(shortcut, move |_app, _sc, event| {
            if event.state() == ShortcutState::Pressed {
                let engine_task = eng.clone();
                let command = cmd.clone();
                tauri::async_runtime::spawn(async move {
                    engine_task.dispatch(command).await;
                });
            }
        })
        .map_err(|e| e.to_string())
    };

    let mut errors = Vec::new();
    if let Err(e) = register_one(next_sc, RemoteCommand::NextSlide) {
        errors.push(format!("NextSlide ({}): {}", config.next_slide, e));
    }
    if let Err(e) = register_one(prev_sc, RemoteCommand::PrevSlide) {
        errors.push(format!("PrevSlide ({}): {}", config.prev_slide, e));
    }
    if let Err(e) = register_one(
        clear_sc,
        RemoteCommand::SetDisplayMode {
            mode: DisplayMode::ClearText,
        },
    ) {
        errors.push(format!("ClearText ({}): {}", config.clear_text, e));
    }

    if errors.is_empty() {
        HotkeySettingsStatus {
            config: config.clone(),
            platform_session,
            supported: true,
            registered: true,
            warning: None,
        }
    } else {
        HotkeySettingsStatus {
            config: config.clone(),
            platform_session,
            supported: true,
            registered: false,
            warning: Some(format!(
                "Sebagian atau seluruh global shortcut gagal didaftarkan: {}",
                errors.join("; ")
            )),
        }
    }
}
