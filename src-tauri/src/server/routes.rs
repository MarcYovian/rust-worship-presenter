use crate::media::{resolve_safe_media_path, MediaPathError};
use crate::server::origin::is_allowed_local_origin;
use crate::server::{ws, ServerState};
use crate::state::remote_session::AuthOutcome;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path, Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower::ServiceExt;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Deserialize)]
pub struct PinAuthRequest {
    pub pin: String,
}

#[derive(Serialize)]
pub struct PinAuthResponse {
    pub token: String,
}

pub fn build_router(state: ServerState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin: &HeaderValue, _| {
            origin
                .to_str()
                .map(is_allowed_local_origin)
                .unwrap_or(false)
        }))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    Router::new()
        .route("/api/remote/auth", post(handle_remote_auth))
        .route("/media/{filename}", get(handle_media_file))
        .route("/ws/view", get(ws::ws_view_handler))
        .route("/ws/remote", get(ws::ws_remote_handler))
        .fallback(handle_spa_asset)
        .layer(cors)
        .with_state(state)
}

async fn handle_remote_auth(
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<PinAuthRequest>,
) -> Response {
    match state
        .session
        .authenticate(addr.ip(), payload.pin.trim())
        .await
    {
        AuthOutcome::Authorized(token) => {
            (StatusCode::OK, Json(PinAuthResponse { token })).into_response()
        }
        AuthOutcome::InvalidPin => (StatusCode::UNAUTHORIZED, "Invalid PIN").into_response(),
        AuthOutcome::RateLimited => (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed PIN attempts. Try again in 60 seconds.",
        )
            .into_response(),
    }
}

/// Serves validated local background/logo media files from `app_data_dir/media/`
/// using streaming `ServeFile` (HTTP `Range` / `206 Partial Content`) with strict
/// path canonicalization containment and `X-Content-Type-Options: nosniff`.
async fn handle_media_file(
    State(state): State<ServerState>,
    Path(filename): Path<String>,
    req: Request,
) -> Response {
    let (safe_path, kind) = match resolve_safe_media_path(&state.media_dir, &filename).await {
        Ok(ok) => ok,
        Err(MediaPathError::InvalidFilename) => {
            return (StatusCode::BAD_REQUEST, "Invalid media filename").into_response();
        }
        Err(MediaPathError::EscapesRoot) => {
            return (StatusCode::FORBIDDEN, "Access denied").into_response();
        }
        Err(MediaPathError::UnsupportedType) => {
            return (StatusCode::UNSUPPORTED_MEDIA_TYPE, "Unsupported media type").into_response();
        }
        Err(MediaPathError::NotFound) => {
            return (StatusCode::NOT_FOUND, "Media file not found").into_response();
        }
    };

    let service = ServeFile::new(&safe_path);
    match service.oneshot(req).await {
        Ok(resp) => {
            let mut response = resp.into_response();
            let headers = response.headers_mut();
            headers.insert(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static(kind.mime_type),
            );
            response
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to stream media").into_response(),
    }
}

/// Serves SPA static assets from `static_dir` when present on disk (dev & `rwp_server`),
/// or falls back to Tauri's embedded `AssetResolver` in production desktop bundles.
async fn handle_spa_asset(State(state): State<ServerState>, req: Request) -> Response {
    let index_html = state.static_dir.join("index.html");
    if tokio::fs::try_exists(&index_html).await.unwrap_or(false) {
        let spa_service = ServeDir::new(&state.static_dir).fallback(ServeFile::new(index_html));
        return match spa_service.oneshot(req).await {
            Ok(resp) => resp.into_response(),
            Err(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to serve static asset",
            )
                .into_response(),
        };
    }

    if let Some(resolver) = &state.embedded_assets {
        let raw_path = req.uri().path().trim_start_matches('/');
        let candidate = if raw_path.is_empty() {
            "index.html"
        } else {
            raw_path
        };

        let resolved = resolver(candidate).or_else(|| {
            // Fall back to index.html for client-side SPA routes (/obs, /stage, /remote, /projector)
            if !candidate.contains('.') {
                resolver("index.html")
            } else {
                None
            }
        });

        if let Some((bytes, mime)) = resolved {
            let mut resp = Response::new(Body::from(bytes));
            let headers = resp.headers_mut();
            if let Ok(ct) = HeaderValue::from_str(&mime) {
                headers.insert(header::CONTENT_TYPE, ct);
            }
            headers.insert(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            return resp;
        }
    }

    (StatusCode::NOT_FOUND, "Frontend assets not found").into_response()
}
