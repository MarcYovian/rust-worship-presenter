use crate::server::origin::is_allowed_local_origin;
use crate::server::ServerState;
use crate::state::presentation::{RemoteCommand, ServerEvent};
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::sync::broadcast;

pub const WS_CLOSE_AUTH_REVOKED: u16 = 4001;

#[derive(Deserialize)]
pub struct RemoteWsQuery {
    pub token: Option<String>,
}

fn check_ws_origin(headers: &HeaderMap) -> bool {
    match headers.get(header::ORIGIN) {
        Some(origin) => origin
            .to_str()
            .map(is_allowed_local_origin)
            .unwrap_or(false),
        None => true,
    }
}

/// Read-only WebSocket for Projector, OBS (/obs), and Stage Display (/stage).
/// Never parses or dispatches incoming text commands.
pub async fn ws_view_handler(
    ws: WebSocketUpgrade,
    headers: HeaderMap,
    State(state): State<ServerState>,
) -> Response {
    if !check_ws_origin(&headers) {
        return (StatusCode::FORBIDDEN, "Disallowed WebSocket origin").into_response();
    }
    ws.on_upgrade(move |socket| handle_view_socket(socket, state))
}

/// PIN-token authenticated bidirectional WebSocket for Mobile Remote (/remote).
/// Validates Origin (anti-CSWSH) and requires a valid `?token=<session_token>` (`401` if missing/invalid).
pub async fn ws_remote_handler(
    ws: WebSocketUpgrade,
    headers: HeaderMap,
    Query(query): Query<RemoteWsQuery>,
    State(state): State<ServerState>,
) -> Response {
    if !check_ws_origin(&headers) {
        return (StatusCode::FORBIDDEN, "Disallowed WebSocket origin").into_response();
    }

    let Some(token) = query.token.filter(|t| !t.trim().is_empty()) else {
        return (StatusCode::UNAUTHORIZED, "Missing session token").into_response();
    };

    if !state.session.verify_token(&token).await {
        return (StatusCode::UNAUTHORIZED, "Invalid or expired session token").into_response();
    }

    ws.on_upgrade(move |socket| handle_remote_socket(socket, state, token))
}

async fn handle_view_socket(socket: WebSocket, state: ServerState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.engine.subscribe();

    if let Ok(snapshot_json) = serde_json::to_string(&state.engine.snapshot().await) {
        if sender
            .send(Message::Text(snapshot_json.into()))
            .await
            .is_err()
        {
            return;
        }
    }

    loop {
        tokio::select! {
            event = rx.recv() => {
                match event {
                    Ok(ev) => {
                        if let Ok(json) = serde_json::to_string(&ev) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(json) = serde_json::to_string(&state.engine.snapshot().await) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    // Strictly read-only: ignore Text/Binary/Pong frames without parsing or dispatching
                    Some(Ok(_)) => {}
                }
            }
        }
    }
}

async fn handle_remote_socket(socket: WebSocket, state: ServerState, token: String) {
    let _conn_guard = state.session.track_connection();
    let (mut sender, mut receiver) = socket.split();

    let mut rev_rx = state.session.subscribe_revocation();
    // Re-check token after subscribing to revocation channel to prevent TOCTOU race
    if !state.session.verify_token(&token).await {
        let close = CloseFrame {
            code: WS_CLOSE_AUTH_REVOKED,
            reason: "Session revoked".into(),
        };
        let _ = sender.send(Message::Close(Some(close))).await;
        let _ = sender.close().await;
        return;
    }

    let mut rx = state.engine.subscribe();

    if let Ok(snapshot_json) = serde_json::to_string(&state.engine.snapshot().await) {
        if sender
            .send(Message::Text(snapshot_json.into()))
            .await
            .is_err()
        {
            return;
        }
    }

    loop {
        tokio::select! {
            biased;
            revoked = rev_rx.changed() => {
                if revoked.is_ok() {
                    let close = CloseFrame {
                        code: WS_CLOSE_AUTH_REVOKED,
                        reason: "Session revoked".into(),
                    };
                    let _ = sender.send(Message::Close(Some(close))).await;
                    let _ = sender.close().await;
                }
                break;
            }
            event = rx.recv() => {
                match event {
                    Ok(ev) => {
                        if let Ok(json) = serde_json::to_string(&ev) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(json) = serde_json::to_string(&state.engine.snapshot().await) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<RemoteCommand>(&text) {
                            Ok(cmd) => {
                                state.engine.dispatch(cmd).await;
                            }
                            Err(err) => {
                                let err_event = ServerEvent::Error {
                                    code: "INVALID_COMMAND".into(),
                                    message: err.to_string(),
                                };
                                if let Ok(json) = serde_json::to_string(&err_event) {
                                    if sender.send(Message::Text(json.into())).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    Some(Ok(_)) => {}
                }
            }
        }
    }
}
