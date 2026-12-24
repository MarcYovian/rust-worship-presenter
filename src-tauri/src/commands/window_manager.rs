use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

pub const PROJECTOR_WINDOW_LABEL: &str = "projector";

/// Resolves the Tauri app URL for the projector window.
/// Must point to `"index.html"` rather than `"projector"` so production Tauri v2
/// bundles serve the SPA entry instead of failing with 404; `src/lib/router.ts`
/// routes the view using the `"projector"` window label.
pub fn projector_webview_url() -> WebviewUrl {
    WebviewUrl::App("index.html".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    pub index: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
    pub platform_session: String,
    pub warning: Option<String>,
}

pub fn detect_platform_session() -> &'static str {
    if cfg!(target_os = "windows") {
        return "windows";
    }
    if cfg!(target_os = "linux") {
        let xdg = std::env::var("XDG_SESSION_TYPE")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if xdg == "wayland" {
            return "wayland";
        }
        if xdg == "x11" {
            return "x11";
        }
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return "wayland";
        }
        if std::env::var_os("DISPLAY").is_some() {
            return "x11";
        }
    }
    "other"
}

fn wayland_monitor_warning(platform_session: &str) -> Option<String> {
    if platform_session == "wayland" {
        Some(
            "Sesi Linux Wayland membatasi pemosisian otomatis jendela lintas monitor. Gunakan sesi X11 (Xorg) atau Windows 10/11 untuk penempatan proyektor otomatis penuh."
                .to_string(),
        )
    } else {
        None
    }
}

pub fn list_monitors(app: &AppHandle) -> AppResult<Vec<MonitorInfo>> {
    let platform_session = detect_platform_session().to_string();
    let warning = wayland_monitor_warning(&platform_session);

    let monitors = app
        .available_monitors()
        .map_err(|e| AppError::Window(format!("Failed to enumerate monitors: {}", e)))?;
    let primary = app.primary_monitor().ok().flatten();

    let mut result = Vec::with_capacity(monitors.len());
    for (index, mon) in monitors.into_iter().enumerate() {
        let pos = *mon.position();
        let size = *mon.size();
        let name = mon
            .name()
            .cloned()
            .unwrap_or_else(|| format!("Monitor {}", index + 1));

        let is_primary = primary.as_ref().is_some_and(|p| {
            p.position() == mon.position() && p.size() == mon.size() && p.name() == mon.name()
        });

        result.push(MonitorInfo {
            id: format!(
                "{}:{},{}:{}x{}",
                index, pos.x, pos.y, size.width, size.height
            ),
            index,
            name,
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
            scale_factor: mon.scale_factor(),
            is_primary,
            platform_session: platform_session.clone(),
            warning: warning.clone(),
        });
    }

    Ok(result)
}

/// Opens (or repositions) the borderless fullscreen `projector` window on the requested monitor.
/// Recovers safely without crashing if the requested monitor was disconnected.
pub fn open_projector_window(app: &AppHandle, monitor_index: Option<usize>) -> AppResult<()> {
    let monitors = app.available_monitors().unwrap_or_default();
    let primary = app.primary_monitor().ok().flatten();

    let target_monitor = if let Some(idx) = monitor_index {
        monitors
            .get(idx)
            .cloned()
            .or_else(|| monitors.first().cloned())
    } else {
        // Prefer first secondary (non-primary) monitor; fall back to primary
        monitors
            .iter()
            .find(|m| {
                primary.as_ref().is_none_or(|p| {
                    p.position() != m.position() || p.size() != m.size() || p.name() != m.name()
                })
            })
            .cloned()
            .or_else(|| primary.clone())
            .or_else(|| monitors.first().cloned())
    };

    if let Some(existing) = app.get_webview_window(PROJECTOR_WINDOW_LABEL) {
        let _ = existing.set_fullscreen(false);
        let _ = existing.set_decorations(false);
        if let Some(mon) = target_monitor {
            let pos = *mon.position();
            let size = *mon.size();
            let _ = existing.set_position(PhysicalPosition::new(pos.x, pos.y));
            let _ = existing.set_size(PhysicalSize::new(size.width, size.height));
        }
        let _ = existing.set_fullscreen(true);
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, PROJECTOR_WINDOW_LABEL, projector_webview_url())
        .title("Worship Projector")
        .decorations(false)
        .resizable(true)
        .visible(false)
        .build()
        .map_err(|e| AppError::Window(format!("Failed to create projector window: {}", e)))?;

    if let Some(mon) = target_monitor {
        let pos = *mon.position();
        let size = *mon.size();
        let _ = window.set_position(PhysicalPosition::new(pos.x, pos.y));
        let _ = window.set_size(PhysicalSize::new(size.width, size.height));
    }

    let _ = window.set_fullscreen(true);
    let _ = window.show();
    Ok(())
}

pub fn close_projector_window(app: &AppHandle) -> AppResult<()> {
    if let Some(win) = app.get_webview_window(PROJECTOR_WINDOW_LABEL) {
        win.close()
            .map_err(|e| AppError::Window(format!("Failed to close projector window: {}", e)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn projector_webview_url_targets_spa_index_html() {
        match projector_webview_url() {
            WebviewUrl::App(path) => {
                assert_eq!(path, PathBuf::from("index.html"));
                assert_ne!(path, PathBuf::from("projector"));
            }
            other => panic!("Expected WebviewUrl::App(\"index.html\"), got {other:?}"),
        }
    }
}
