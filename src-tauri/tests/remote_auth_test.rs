use futures_util::{SinkExt, StreamExt};
use reqwest::header::{HeaderValue, ORIGIN};
use reqwest::StatusCode;
use rust_worship_presenter_lib::server::ws::WS_CLOSE_AUTH_REVOKED;
use rust_worship_presenter_lib::server::{self, ServerState};
use rust_worship_presenter_lib::state::presentation::{
    PresentationEngine, RemoteCommand, ScheduleDetail, ScheduleItemSummary, ServerEvent, SlideEntry,
};
use rust_worship_presenter_lib::state::remote_session::{AuthOutcome, RemoteSession};
use serde_json::json;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;
use tempfile::tempdir;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Error as WsError;
use tokio_tungstenite::tungstenite::Message;

async fn spawn_auth_server() -> (
    u16,
    PresentationEngine,
    RemoteSession,
    tempfile::TempDir,
    tokio::task::JoinHandle<()>,
) {
    let tmp = tempdir().expect("tempdir");
    let static_dir = tmp.path().join("dist");
    let media_dir = tmp.path().join("media");
    tokio::fs::create_dir_all(&static_dir).await.expect("dist");
    tokio::fs::create_dir_all(&media_dir).await.expect("media");

    let engine = PresentationEngine::new();
    engine
        .load_schedule(ScheduleDetail {
            id: "sched_auth".to_string(),
            name: "Ibadah".to_string(),
            service_date: None,
            items: vec![ScheduleItemSummary {
                id: "item_1".to_string(),
                item_type: "song".to_string(),
                title: "Lagu Uji".to_string(),
                reference_id: None,
                theme_id: None,
                slides: vec![
                    SlideEntry {
                        index: 0,
                        section_type: "verse".to_string(),
                        section_label: "Verse 1".to_string(),
                        text: "Slide 1".to_string(),
                        reference: None,
                    },
                    SlideEntry {
                        index: 1,
                        section_type: "chorus".to_string(),
                        section_label: "Chorus".to_string(),
                        text: "Slide 2".to_string(),
                        reference: None,
                    },
                ],
            }],
        })
        .await;

    let session = RemoteSession::new();
    let (listener, addr) = server::bind_local_server(0).await.expect("bind");
    let state = ServerState {
        engine: engine.clone(),
        session: session.clone(),
        media_dir,
        static_dir,
        embedded_assets: None,
    };

    let handle = tokio::spawn(async move {
        let _ = server::serve_with_listener(listener, state).await;
    });

    (addr.port(), engine, session, tmp, handle)
}

#[tokio::test]
async fn pin_auth_rate_limiting_and_ip_isolation() {
    let (port, _engine, session, _tmp, handle) = spawn_auth_server().await;
    let pin = session.current_pin().await;
    let wrong = if pin == "0000" { "9999" } else { "0000" };
    let client = reqwest::Client::new();

    // 5 failed attempts return 401
    for _ in 0..5 {
        let resp = client
            .post(format!("http://127.0.0.1:{}/api/remote/auth", port))
            .json(&json!({ "pin": wrong }))
            .send()
            .await
            .expect("post wrong pin");
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    // 6th attempt returns 429 even with correct PIN
    let limited = client
        .post(format!("http://127.0.0.1:{}/api/remote/auth", port))
        .json(&json!({ "pin": pin }))
        .send()
        .await
        .expect("post rate limited");
    assert_eq!(limited.status(), StatusCode::TOO_MANY_REQUESTS);

    // Verify different IP is unaffected at session layer
    let other_ip = IpAddr::V4(Ipv4Addr::new(192, 168, 10, 55));
    match session.authenticate(other_ip, &pin).await {
        AuthOutcome::Authorized(tok) => assert!(session.verify_token(&tok).await),
        other => panic!("Expected different IP to authorize, got {:?}", other),
    }

    handle.abort();
}

#[tokio::test]
async fn ws_remote_auth_error_reporting_revocation_and_cswsh_cors() {
    let (port, _engine, session, _tmp, handle) = spawn_auth_server().await;
    let pin = session.current_pin().await;
    let client = reqwest::Client::new();

    // CORS allows private LAN origin, blocks public origin
    let lan_cors = client
        .get(format!("http://127.0.0.1:{}/obs", port))
        .header(
            ORIGIN,
            HeaderValue::from_static("http://192.168.1.44:38450"),
        )
        .send()
        .await
        .expect("cors lan");
    assert_eq!(
        lan_cors
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("http://192.168.1.44:38450")
    );

    let evil_cors = client
        .get(format!("http://127.0.0.1:{}/obs", port))
        .header(ORIGIN, HeaderValue::from_static("https://evil.example"))
        .send()
        .await
        .expect("cors evil");
    assert!(
        !evil_cors
            .headers()
            .contains_key("access-control-allow-origin"),
        "public origin must NOT receive Access-Control-Allow-Origin"
    );

    // /ws/remote without token -> 401 Unauthorized (NOT 400!)
    let no_token_err =
        tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/remote", port))
            .await
            .expect_err("missing token must fail");
    match no_token_err {
        WsError::Http(resp) => assert_eq!(resp.status(), StatusCode::UNAUTHORIZED),
        other => panic!("Expected HTTP 401, got {:?}", other),
    }

    // /ws/remote with invalid token -> 401 Unauthorized
    let bad_token_err = tokio_tungstenite::connect_async(format!(
        "ws://127.0.0.1:{}/ws/remote?token=bogus-token",
        port
    ))
    .await
    .expect_err("invalid token must fail");
    match bad_token_err {
        WsError::Http(resp) => assert_eq!(resp.status(), StatusCode::UNAUTHORIZED),
        other => panic!("Expected HTTP 401, got {:?}", other),
    }

    // Obtain valid token via HTTP
    let auth_resp = client
        .post(format!("http://127.0.0.1:{}/api/remote/auth", port))
        .json(&json!({ "pin": pin }))
        .send()
        .await
        .expect("auth ok");
    assert_eq!(auth_resp.status(), StatusCode::OK);
    let token = auth_resp.json::<serde_json::Value>().await.expect("json")["token"]
        .as_str()
        .expect("token")
        .to_string();

    // CSWSH protection: evil Origin rejected with 403 even with valid token
    let mut evil_ws_req = format!("ws://127.0.0.1:{}/ws/remote?token={}", port, token)
        .into_client_request()
        .expect("req");
    evil_ws_req
        .headers_mut()
        .insert(ORIGIN, HeaderValue::from_static("https://attacker.example"));
    let evil_ws_err = tokio_tungstenite::connect_async(evil_ws_req)
        .await
        .expect_err("evil origin must fail");
    match evil_ws_err {
        WsError::Http(resp) => assert_eq!(resp.status(), StatusCode::FORBIDDEN),
        other => panic!("Expected HTTP 403 for CSWSH, got {:?}", other),
    }

    // Valid LAN Origin succeeds
    let mut valid_ws_req = format!("ws://127.0.0.1:{}/ws/remote?token={}", port, token)
        .into_client_request()
        .expect("req");
    valid_ws_req.headers_mut().insert(
        ORIGIN,
        HeaderValue::from_static("http://192.168.1.44:38450"),
    );
    let (mut ws_remote, _) = tokio_tungstenite::connect_async(valid_ws_req)
        .await
        .expect("connect valid remote");

    // Initial StateSnapshot received & active_connection_count == 1
    let _ = tokio::time::timeout(Duration::from_secs(2), ws_remote.next())
        .await
        .expect("snapshot timeout");
    assert_eq!(session.active_connection_count(), 1);

    // Valid command updates presentation
    ws_remote
        .send(Message::Text(
            serde_json::to_string(&RemoteCommand::NextSlide)
                .expect("json")
                .into(),
        ))
        .await
        .expect("send next");
    let next_msg = tokio::time::timeout(Duration::from_secs(2), ws_remote.next())
        .await
        .expect("next timeout")
        .expect("stream")
        .expect("frame");
    let ev: ServerEvent =
        serde_json::from_str(next_msg.to_text().expect("text")).expect("parse ev");
    match ev {
        ServerEvent::PresentationUpdated { state } => assert_eq!(state.active_slide_index, 1),
        other => panic!("Expected PresentationUpdated, got {:?}", other),
    }

    // Invalid JSON command returns ServerEvent::Error directly to this socket
    ws_remote
        .send(Message::Text("{invalid json".into()))
        .await
        .expect("send bad json");
    let err_msg = tokio::time::timeout(Duration::from_secs(2), ws_remote.next())
        .await
        .expect("error timeout")
        .expect("stream")
        .expect("frame");
    let err_ev: ServerEvent =
        serde_json::from_str(err_msg.to_text().expect("text")).expect("parse error");
    match err_ev {
        ServerEvent::Error { code, message } => {
            assert_eq!(code, "INVALID_COMMAND");
            assert!(!message.is_empty());
        }
        other => panic!("Expected ServerEvent::Error, got {:?}", other),
    }

    // regenerate_pin() MUST immediately close active /ws/remote socket with code 4001!
    let _new_pin = session.regenerate_pin().await;
    let close_frame = tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(Ok(frame)) = ws_remote.next().await {
            if let Message::Close(cf) = frame {
                return cf;
            }
        }
        None
    })
    .await
    .expect("close timeout");

    let cf = close_frame.expect("expected explicit CloseFrame on revocation");
    assert_eq!(u16::from(cf.code), WS_CLOSE_AUTH_REVOKED);

    drop(ws_remote);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        session.active_connection_count(),
        0,
        "RAII guard must decrement active connection count"
    );

    // Old token rejected after revocation
    let revoked_err = tokio_tungstenite::connect_async(format!(
        "ws://127.0.0.1:{}/ws/remote?token={}",
        port, token
    ))
    .await
    .expect_err("revoked token must fail");
    match revoked_err {
        WsError::Http(resp) => assert_eq!(resp.status(), StatusCode::UNAUTHORIZED),
        other => panic!("Expected HTTP 401 after revocation, got {:?}", other),
    }

    handle.abort();
}
