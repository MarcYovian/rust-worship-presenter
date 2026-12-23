use rust_worship_presenter_lib::db;
use rust_worship_presenter_lib::db::bible_repo;
use rust_worship_presenter_lib::db::schedules_repo::{
    self, SaveScheduleInput, SaveScheduleItemInput,
};
use rust_worship_presenter_lib::db::songs_repo;
use rust_worship_presenter_lib::db::themes_repo;
use rust_worship_presenter_lib::importers::{bible_importer, songs_importer};
use rust_worship_presenter_lib::server::{self, ServerState};
use rust_worship_presenter_lib::state::presentation::{PresentationEngine, SlideEntry};
use rust_worship_presenter_lib::state::remote_session::RemoteSession;
use rust_worship_presenter_lib::DEFAULT_SERVER_PORT;
use serde_json::json;
use std::io::{self, Write};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, BufReader};

struct CliArgs {
    db_path: PathBuf,
    media_dir: PathBuf,
    static_dir: PathBuf,
    port: u16,
    import_songs: Vec<PathBuf>,
    import_bible: Option<PathBuf>,
    build_schedule_from_db: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut db_path = PathBuf::from("./worship.db");
    let mut media_dir = PathBuf::from("./media");
    let mut static_dir = PathBuf::from("./dist");
    let mut port = DEFAULT_SERVER_PORT;
    let mut import_songs = Vec::new();
    let mut import_bible = None;
    let mut build_schedule_from_db = false;

    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--db" => {
                let val = args.next().ok_or("--db requires a path")?;
                db_path = PathBuf::from(val);
            }
            "--media-dir" => {
                let val = args.next().ok_or("--media-dir requires a path")?;
                media_dir = PathBuf::from(val);
            }
            "--static-dir" => {
                let val = args.next().ok_or("--static-dir requires a path")?;
                static_dir = PathBuf::from(val);
            }
            "--port" => {
                let val = args.next().ok_or("--port requires a port number")?;
                port = val
                    .parse::<u16>()
                    .map_err(|e| format!("Invalid --port '{}': {}", val, e))?;
            }
            "--import-songs" => {
                let val = args.next().ok_or("--import-songs requires a file path")?;
                import_songs.push(PathBuf::from(val));
            }
            "--import-bible" => {
                let val = args.next().ok_or("--import-bible requires a file path")?;
                import_bible = Some(PathBuf::from(val));
            }
            "--build-schedule-from-db" => {
                build_schedule_from_db = true;
            }
            "--help" | "-h" => {
                return Err(
                    "Usage: rwp_server [--db <path>] [--media-dir <path>] [--static-dir <path>] [--port <port>] [--import-songs <path>]... [--import-bible <path>] [--build-schedule-from-db]"
                        .to_string(),
                );
            }
            other => {
                return Err(format!("Unknown argument: {}", other));
            }
        }
    }

    Ok(CliArgs {
        db_path,
        media_dir,
        static_dir,
        port,
        import_songs,
        import_bible,
        build_schedule_from_db,
    })
}

async fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args().map_err(|msg| io::Error::new(io::ErrorKind::InvalidInput, msg))?;

    tokio::fs::create_dir_all(&args.media_dir).await?;
    let pool = db::init_db(&args.db_path).await?;

    for song_file in &args.import_songs {
        songs_importer::import_songs_file(&pool, song_file).await?;
    }

    if let Some(bible_file) = &args.import_bible {
        bible_importer::import_bible_file(&pool, bible_file).await?;
    }

    let engine = PresentationEngine::new();
    let session = RemoteSession::new();

    let default_theme = themes_repo::get_default_theme(&pool).await?;
    engine.set_active_theme(default_theme).await;

    if args.build_schedule_from_db {
        let mut items: Vec<SaveScheduleItemInput> = Vec::new();

        let songs = songs_repo::list_songs(&pool, Some(20)).await?;
        for summary in songs {
            let detail = songs_repo::get_song(&pool, &summary.id).await?;
            let slides = songs_repo::song_sections_to_slides(&detail.sections);
            items.push(SaveScheduleItemInput {
                id: None,
                item_type: "song".to_string(),
                title: detail.title,
                reference_id: Some(detail.id),
                theme_id: detail.default_theme_id,
                slides,
            });
        }

        // Include a real Bible passage from imported TB database if present
        let bible_search = bible_repo::search_bible(&pool, "Yoh 3:16-18", Some(10)).await?;
        let bible_verses = if !bible_search.verses.is_empty() {
            bible_search.verses
        } else {
            bible_repo::search_bible(&pool, "kasih", Some(3))
                .await?
                .verses
        };
        if !bible_verses.is_empty() {
            let bible_item = bible_repo::verses_to_schedule_item(&bible_verses);
            items.push(SaveScheduleItemInput {
                id: None,
                item_type: bible_item.item_type,
                title: bible_item.title,
                reference_id: None,
                theme_id: None,
                slides: bible_item.slides,
            });
        }

        // Include an announcement slide so all three ScheduleItemType values are exercised
        items.push(SaveScheduleItemInput {
            id: None,
            item_type: "announcement".to_string(),
            title: "Warta Jemaat".to_string(),
            reference_id: None,
            theme_id: None,
            slides: vec![SlideEntry {
                index: 0,
                section_type: "other".to_string(),
                section_label: "Pengumuman".to_string(),
                text:
                    "Selamat datang di Ibadah Minggu.\nMohon menonaktifkan nada dering ponsel Anda."
                        .to_string(),
                reference: None,
            }],
        });

        let saved_schedule = schedules_repo::save_schedule(
            &pool,
            SaveScheduleInput {
                id: None,
                name: "Ibadah Minggu".to_string(),
                service_date: Some("2026-12-20".to_string()),
                items,
            },
        )
        .await?;

        engine.load_schedule(saved_schedule).await;
    }

    let (listener, local_addr) = server::bind_local_server(args.port).await?;
    let initial_pin = session.current_pin().await;

    let ready_line = json!({
        "ready": true,
        "port": local_addr.port(),
        "pin": initial_pin,
    });
    println!("{}", ready_line);
    let _ = io::stdout().flush();

    let server_state = ServerState {
        engine,
        session: session.clone(),
        media_dir: args.media_dir,
        static_dir: args.static_dir,
        embedded_assets: None,
    };

    // Local process control over stdin (strictly local IPC, zero network backdoor)
    let stdin_session = session;
    tokio::spawn(async move {
        let mut lines = BufReader::new(tokio::io::stdin()).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            match line.trim() {
                "regenerate-pin" => {
                    let new_pin = stdin_session.regenerate_pin().await;
                    let ev = json!({
                        "event": "pin_regenerated",
                        "pin": new_pin,
                    });
                    println!("{}", ev);
                    let _ = io::stdout().flush();
                }
                "quit" | "shutdown" => {
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    });

    server::serve_with_listener(listener, server_state).await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    let _ = tracing_subscriber::fmt().with_writer(io::stderr).try_init();

    if let Err(err) = run_server().await {
        eprintln!("rwp_server error: {}", err);
        std::process::exit(1);
    }
}
