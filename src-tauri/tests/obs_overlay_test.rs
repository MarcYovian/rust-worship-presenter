use futures_util::{SinkExt, StreamExt};
use reqwest::header::{HeaderValue, RANGE};
use reqwest::StatusCode;
use rust_worship_presenter_lib::server::{self, ServerState};
use rust_worship_presenter_lib::state::presentation::{
    DisplayMode, PresentationEngine, RemoteCommand, ScheduleDetail, ScheduleItemSummary,
    ServerEvent, SlideEntry,
};
use rust_worship_presenter_lib::state::remote_session::RemoteSession;
use serde_json::json;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use tokio_tungstenite::tungstenite::Message;

fn build_sample_schedule() -> ScheduleDetail {
    ScheduleDetail {
        id: "sched_obs".to_string(),
        name: "Ibadah Streaming".to_string(),
        service_date: Some("2026-12-20".to_string()),
        items: vec![ScheduleItemSummary {
            id: "item_song_1".to_string(),
            item_type: "song".to_string(),
            title: "Besar Setia-Mu".to_string(),
            reference_id: None,
            theme_id: None,
            slides: vec![
                SlideEntry {
                    index: 0,
                    section_type: "verse".to_string(),
                    section_label: "Verse 1".to_string(),
                    text: "Besar setia-Mu, ya Tuhan Bapaku".to_string(),
                    reference: None,
                },
                SlideEntry {
                    index: 1,
                    section_type: "chorus".to_string(),
                    section_label: "Chorus".to_string(),
                    text: "Besar setia-Mu, besar setia-Mu".to_string(),
                    reference: None,
                },
            ],
        }],
    }
}

async fn spawn_test_server() -> (
    u16,
    PresentationEngine,
    RemoteSession,
    tempfile::TempDir,
    tokio::task::JoinHandle<()>,
) {
    let tmp = tempdir().expect("tempdir");
    let static_dir = tmp.path().join("dist");
    let media_dir = tmp.path().join("media");
    tokio::fs::create_dir_all(&static_dir)
        .await
        .expect("mkdir dist");
    tokio::fs::create_dir_all(&media_dir)
        .await
        .expect("mkdir media");
    tokio::fs::write(
        static_dir.join("index.html"),
        "<!doctype html><html><body><div id=\"app\">RWP SPA</div></body></html>",
    )
    .await
    .expect("write index.html");

    let engine = PresentationEngine::new();
    engine.load_schedule(build_sample_schedule()).await;
    let session = RemoteSession::new();

    let (listener, addr) = server::bind_local_server(0).await.expect("bind ephemeral");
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
async fn obs_routes_ws_view_read_only_and_display_modes() {
    let (port, engine, _session, _tmp, handle) = spawn_test_server().await;
    let client = reqwest::Client::new();

    // SPA routes return 200 HTML
    for route in ["/obs", "/stage", "/remote"] {
        let resp = client
            .get(format!("http://127.0.0.1:{}{}", port, route))
            .send()
            .await
            .expect("GET spa route");
        assert_eq!(resp.status(), StatusCode::OK, "route {}", route);
        let body = resp.text().await.expect("body");
        assert!(body.contains("RWP SPA"));
    }

    // Connect /ws/view and verify initial StateSnapshot includes activeTheme
    let (mut ws_view, _) =
        tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/view", port))
            .await
            .expect("connect /ws/view");

    let first_msg = tokio::time::timeout(Duration::from_secs(2), ws_view.next())
        .await
        .expect("snapshot timeout")
        .expect("snapshot stream")
        .expect("snapshot frame");
    let snapshot: ServerEvent =
        serde_json::from_str(first_msg.to_text().expect("text")).expect("parse snapshot");
    match snapshot {
        ServerEvent::StateSnapshot {
            state,
            active_schedule,
            active_theme,
        } => {
            assert_eq!(state.active_slide_index, 0);
            assert!(active_schedule.is_some());
            assert!(active_theme.is_some());
        }
        other => panic!("Expected StateSnapshot, got {:?}", other),
    }

    // Attempt mutating commands on /ws/view — MUST be ignored (strictly read-only)
    ws_view
        .send(Message::Text(
            serde_json::to_string(&RemoteCommand::NextSlide)
                .expect("json")
                .into(),
        ))
        .await
        .expect("send ignored cmd");
    ws_view
        .send(Message::Text(
            serde_json::to_string(&RemoteCommand::SetDisplayMode {
                mode: DisplayMode::BlackScreen,
            })
            .expect("json")
            .into(),
        ))
        .await
        .expect("send ignored mode");

    tokio::time::sleep(Duration::from_millis(80)).await;
    let state_after_view_attempt = engine.current_state().await;
    assert_eq!(state_after_view_attempt.active_slide_index, 0);
    assert_eq!(state_after_view_attempt.display_mode, DisplayMode::Live);

    // Broadcast ClearText -> BlackScreen -> Logo -> Live and verify /ws/view receives all
    for expected_mode in [
        DisplayMode::ClearText,
        DisplayMode::BlackScreen,
        DisplayMode::Logo,
        DisplayMode::Live,
    ] {
        engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: expected_mode,
            })
            .await;

        let msg = tokio::time::timeout(Duration::from_secs(2), ws_view.next())
            .await
            .expect("mode timeout")
            .expect("mode stream")
            .expect("mode frame");
        let ev: ServerEvent =
            serde_json::from_str(msg.to_text().expect("text")).expect("parse event");
        match ev {
            ServerEvent::PresentationUpdated { state } => {
                assert_eq!(state.display_mode, expected_mode);
            }
            other => panic!("Expected PresentationUpdated, got {:?}", other),
        }
    }

    handle.abort();
}

#[tokio::test]
async fn media_endpoint_enforces_range_nosniff_and_blocks_traversal_and_symlinks() {
    let (port, _engine, _session, tmp, handle) = spawn_test_server().await;
    let media_dir = tmp.path().join("media");

    // Write valid PNG and MP4 files
    let mut png_data = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png_data.extend_from_slice(&[1u8; 32]);
    tokio::fs::write(media_dir.join("logo.png"), &png_data)
        .await
        .expect("write logo.png");

    let mut mp4_data = b"\x00\x00\x00\x18ftypmp42".to_vec();
    mp4_data.extend_from_slice(&[7u8; 256]);
    tokio::fs::write(media_dir.join("loop.mp4"), &mp4_data)
        .await
        .expect("write loop.mp4");

    // Write disallowed SVG inside media dir
    tokio::fs::write(media_dir.join("evil.svg"), b"<svg></svg>")
        .await
        .expect("write evil.svg");

    let client = reqwest::Client::new();

    // Valid PNG returns 200 + nosniff
    let png_resp = client
        .get(format!("http://127.0.0.1:{}/media/logo.png", port))
        .send()
        .await
        .expect("GET logo.png");
    assert_eq!(png_resp.status(), StatusCode::OK);
    assert_eq!(
        png_resp
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        png_resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );

    // HTTP Range request for MP4 video returns 206 Partial Content
    let range_resp = client
        .get(format!("http://127.0.0.1:{}/media/loop.mp4", port))
        .header(RANGE, HeaderValue::from_static("bytes=0-15"))
        .send()
        .await
        .expect("GET range mp4");
    assert_eq!(range_resp.status(), StatusCode::PARTIAL_CONTENT);
    assert!(range_resp.headers().contains_key("content-range"));
    assert_eq!(
        range_resp
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    let partial_bytes = range_resp.bytes().await.expect("partial bytes");
    assert_eq!(partial_bytes.len(), 16);
    assert_eq!(&partial_bytes[..], &mp4_data[..16]);

    // Disallowed extension blocked
    let svg_resp = client
        .get(format!("http://127.0.0.1:{}/media/evil.svg", port))
        .send()
        .await
        .expect("GET evil.svg");
    assert_eq!(svg_resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

    // Encoded traversal blocked
    let trav_resp = client
        .get(format!("http://127.0.0.1:{}/media/..%2Fsecret.png", port))
        .send()
        .await
        .expect("GET traversal");
    assert_eq!(trav_resp.status(), StatusCode::BAD_REQUEST);

    // Symlink escaping media_dir blocked with 403
    #[cfg(unix)]
    {
        let outside = tmp.path().join("outside.png");
        tokio::fs::write(&outside, &png_data)
            .await
            .expect("write outside");
        std::os::unix::fs::symlink(&outside, media_dir.join("symlink_escape.png"))
            .expect("symlink");

        let sym_resp = client
            .get(format!(
                "http://127.0.0.1:{}/media/symlink_escape.png",
                port
            ))
            .send()
            .await
            .expect("GET symlink");
        assert_eq!(sym_resp.status(), StatusCode::FORBIDDEN);
    }

    handle.abort();
}

#[tokio::test]
async fn benchmark_nfr001_ws_remote_to_view_200_roundtrips_under_50ms() {
    let (port, _engine, session, _tmp, handle) = spawn_test_server().await;
    let pin = session.current_pin().await;

    let client = reqwest::Client::new();
    let auth_resp = client
        .post(format!("http://127.0.0.1:{}/api/remote/auth", port))
        .json(&json!({ "pin": pin }))
        .send()
        .await
        .expect("auth post");
    assert_eq!(auth_resp.status(), StatusCode::OK);
    let auth_body: serde_json::Value = auth_resp.json().await.expect("auth json");
    let token = auth_body["token"].as_str().expect("token string");

    let (mut ws_view, _) =
        tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/view", port))
            .await
            .expect("connect view");
    let (mut ws_remote, _) = tokio_tungstenite::connect_async(format!(
        "ws://127.0.0.1:{}/ws/remote?token={}",
        port, token
    ))
    .await
    .expect("connect remote");

    // Drain initial snapshots
    let _ = ws_view.next().await;
    let _ = ws_remote.next().await;

    let mut latencies_ms = Vec::with_capacity(200);
    for i in 0..200usize {
        let cmd = if i % 2 == 0 {
            RemoteCommand::NextSlide
        } else {
            RemoteCommand::PrevSlide
        };
        let expected_idx = if i % 2 == 0 { 1 } else { 0 };
        let payload = serde_json::to_string(&cmd).expect("cmd json");

        let start = Instant::now();
        ws_remote
            .send(Message::Text(payload.into()))
            .await
            .expect("send cmd");

        let view_msg = tokio::time::timeout(Duration::from_secs(2), ws_view.next())
            .await
            .expect("view recv timeout")
            .expect("view stream")
            .expect("view frame");
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

        let ev: ServerEvent =
            serde_json::from_str(view_msg.to_text().expect("text")).expect("parse ev");
        match ev {
            ServerEvent::PresentationUpdated { state } => {
                assert_eq!(state.active_slide_index, expected_idx);
            }
            other => panic!("Unexpected event: {:?}", other),
        }

        // Also drain remote's broadcast echo
        let _ = ws_remote.next().await;
        latencies_ms.push(elapsed_ms);
    }

    latencies_ms.sort_by(|a, b| a.total_cmp(b));
    let p50 = latencies_ms[latencies_ms.len() / 2];
    let p95 = latencies_ms[(latencies_ms.len() * 95) / 100];
    let max = *latencies_ms.last().expect("non-empty");

    println!(
        "[NFR-001 BENCHMARK 200 WS ROUNDTRIPS] P50={:.3}ms, P95={:.3}ms, Max={:.3}ms",
        p50, p95, max
    );
    assert!(
        p95 < 50.0,
        "NFR-001 violation: WS P95 latency {:.3}ms >= 50ms",
        p95
    );
    assert!(
        max < 50.0,
        "NFR-001 violation: WS max latency {:.3}ms >= 50ms",
        max
    );

    handle.abort();
}
