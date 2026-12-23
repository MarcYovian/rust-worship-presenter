use rust_worship_presenter_lib::db;
use rust_worship_presenter_lib::db::schedules_repo::{
    self, SaveScheduleInput, SaveScheduleItemInput,
};
use rust_worship_presenter_lib::db::songs_repo::{self, SaveSongInput, SongSectionInput};
use rust_worship_presenter_lib::db::themes_repo::{self, SaveThemeInput};
use rust_worship_presenter_lib::importers::songs_importer;
use rust_worship_presenter_lib::media::{self, MediaPathError};
use rust_worship_presenter_lib::state::presentation::{
    ObsLowerThirdStyle, ProjectorStyle, SlideEntry,
};
use std::time::Instant;
use tempfile::tempdir;

#[tokio::test]
async fn songs_crud_atomic_fts5_and_injection_safety() {
    let pool = db::init_in_memory_db().await.expect("init memory db");

    // Create song
    let created = songs_repo::save_song(
        &pool,
        SaveSongInput {
            id: None,
            title: "Besar Setia-Mu".to_string(),
            author: Some("Thomas Chisholm".to_string()),
            copyright: Some("Public Domain".to_string()),
            default_theme_id: None,
            sections: vec![
                SongSectionInput {
                    id: None,
                    section_type: "verse".to_string(),
                    label: "Verse 1".to_string(),
                    sort_order: Some(0),
                    slides: vec![
                        "Besar setia-Mu, ya Tuhan Bapaku\nTiada bayang perubahan pada-Mu"
                            .to_string(),
                    ],
                },
                SongSectionInput {
                    id: None,
                    section_type: "chorus".to_string(),
                    label: "Chorus".to_string(),
                    sort_order: Some(1),
                    slides: vec![
                        "Besar setia-Mu, besar setia-Mu\nSetiap pagi kulihat rahmat-Mu".to_string(),
                    ],
                },
            ],
        },
    )
    .await
    .expect("create song");

    assert_eq!(created.sections.len(), 2);

    let fetched = songs_repo::get_song(&pool, &created.id)
        .await
        .expect("get song");
    assert_eq!(fetched.title, "Besar Setia-Mu");
    assert_eq!(fetched.sections[1].section_type, "chorus");

    // Search by title & lyric snippet via FTS5
    let by_title = songs_repo::search_songs_fts(&pool, "Setia-Mu", None)
        .await
        .expect("search title");
    assert_eq!(by_title.len(), 1);
    assert_eq!(by_title[0].id, created.id);

    let by_lyric = songs_repo::search_songs_fts(&pool, "kulihat rahmat", None)
        .await
        .expect("search lyric");
    assert_eq!(by_lyric.len(), 1);

    // Update lyrics and verify atomic FTS5 synchronization
    let updated = songs_repo::save_song(
        &pool,
        SaveSongInput {
            id: Some(created.id.clone()),
            title: "Besar Setia-Mu (Revisi)".to_string(),
            author: Some("Thomas Chisholm".to_string()),
            copyright: None,
            default_theme_id: None,
            sections: vec![SongSectionInput {
                id: None,
                section_type: "chorus".to_string(),
                label: "Chorus".to_string(),
                sort_order: Some(0),
                slides: vec!["Anugerah ajaib melimpah selamanya".to_string()],
            }],
        },
    )
    .await
    .expect("update song");
    assert_eq!(updated.id, created.id);

    let stale_hits = songs_repo::search_songs_fts(&pool, "kulihat rahmat", None)
        .await
        .expect("old lyric search");
    assert!(stale_hits.is_empty(), "old lyrics must be purged from FTS5");

    let fresh_hits = songs_repo::search_songs_fts(&pool, "anugerah ajaib", None)
        .await
        .expect("new lyric search");
    assert_eq!(fresh_hits.len(), 1);

    // FTS5 special-character & injection safety
    let hostile_queries = [
        "\"unterminated",
        "title:foo OR 1=1",
        "NOT (anugerah) * ^ -foo NEAR/2",
        "'; DROP TABLE songs; --",
        "*** --- ::: () \"\"",
    ];
    for q in hostile_queries {
        let res = songs_repo::search_songs_fts(&pool, q, None).await;
        assert!(res.is_ok(), "hostile FTS5 query must not fail: {}", q);
    }

    // Delete song and verify removal from songs & FTS5
    songs_repo::delete_song(&pool, &created.id)
        .await
        .expect("delete song");
    assert!(songs_repo::get_song(&pool, &created.id).await.is_err());
    let after_del = songs_repo::search_songs_fts(&pool, "anugerah", None)
        .await
        .expect("search after delete");
    assert!(after_del.is_empty());
}

#[tokio::test]
async fn schedules_and_themes_crud_and_reorder() {
    let pool = db::init_in_memory_db().await.expect("init memory db");

    // Seeded default theme exists
    let themes = themes_repo::list_themes(&pool).await.expect("list themes");
    assert_eq!(themes.len(), 1);
    assert_eq!(themes[0].id, "theme_default");
    assert!(themes[0].is_default);

    // Reject path traversal in theme media filename
    let bad_theme = themes_repo::save_theme(
        &pool,
        SaveThemeInput {
            id: None,
            name: "Bad Theme".to_string(),
            is_default: false,
            projector_style: ProjectorStyle {
                background_media: Some("../etc/passwd.png".to_string()),
                ..ProjectorStyle::default()
            },
            obs_lower_third_style: ObsLowerThirdStyle::default(),
            logo_media_path: None,
        },
    )
    .await;
    assert!(bad_theme.is_err(), "traversal filename must be rejected");

    // Save valid custom theme and make default
    let custom_theme = themes_repo::save_theme(
        &pool,
        SaveThemeInput {
            id: None,
            name: "Sunday Morning Gold".to_string(),
            is_default: true,
            projector_style: ProjectorStyle {
                background_color: "#111827".to_string(),
                background_media: Some("bg_gold.png".to_string()),
                ..ProjectorStyle::default()
            },
            obs_lower_third_style: ObsLowerThirdStyle {
                max_lines: 3,
                ..ObsLowerThirdStyle::default()
            },
            logo_media_path: Some("church_logo.png".to_string()),
        },
    )
    .await
    .expect("save theme");
    assert!(custom_theme.is_default);

    let default_now = themes_repo::get_default_theme(&pool)
        .await
        .expect("get default theme");
    assert_eq!(default_now.id, custom_theme.id);

    // Create a song, then build a schedule with song + bible + announcement
    let song = songs_repo::save_song(
        &pool,
        SaveSongInput {
            id: None,
            title: "Kasih Pasti Lemah Lembut".to_string(),
            author: None,
            copyright: None,
            default_theme_id: Some(custom_theme.id.clone()),
            sections: vec![SongSectionInput {
                id: None,
                section_type: "chorus".to_string(),
                label: "Chorus".to_string(),
                sort_order: Some(0),
                slides: vec!["Ajarilah kami ini saling mengasihi".to_string()],
            }],
        },
    )
    .await
    .expect("save song");

    let saved_sched = schedules_repo::save_schedule(
        &pool,
        SaveScheduleInput {
            id: None,
            name: "Ibadah Minggu Pagi".to_string(),
            service_date: Some("2026-12-27".to_string()),
            items: vec![
                SaveScheduleItemInput {
                    id: None,
                    item_type: "song".to_string(),
                    title: song.title.clone(),
                    reference_id: Some(song.id.clone()),
                    theme_id: Some(custom_theme.id.clone()),
                    slides: vec![], // auto-resolved from songs table
                },
                SaveScheduleItemInput {
                    id: None,
                    item_type: "announcement".to_string(),
                    title: "Warta Jemaat".to_string(),
                    reference_id: None,
                    theme_id: None,
                    slides: vec![SlideEntry {
                        index: 0,
                        section_type: "other".to_string(),
                        section_label: "Pengumuman".to_string(),
                        text: "Persekutuan Doa Rabu pukul 19.00 WIB".to_string(),
                        reference: None,
                    }],
                },
            ],
        },
    )
    .await
    .expect("save schedule");

    assert_eq!(saved_sched.items.len(), 2);
    assert_eq!(saved_sched.items[0].slides.len(), 1);
    assert_eq!(
        saved_sched.items[0].slides[0].text,
        "Ajarilah kami ini saling mengasihi"
    );

    // Reorder items
    let reversed_ids = vec![
        saved_sched.items[1].id.clone(),
        saved_sched.items[0].id.clone(),
    ];
    let reordered = schedules_repo::reorder_schedule_items(&pool, &saved_sched.id, &reversed_ids)
        .await
        .expect("reorder");
    assert_eq!(reordered.items[0].title, "Warta Jemaat");
    assert_eq!(reordered.items[1].title, "Kasih Pasti Lemah Lembut");

    let list = schedules_repo::list_schedules(&pool)
        .await
        .expect("list schedules");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].item_count, 2);

    schedules_repo::delete_schedule(&pool, &saved_sched.id)
        .await
        .expect("delete schedule");
    assert!(schedules_repo::get_schedule(&pool, &saved_sched.id)
        .await
        .is_err());

    themes_repo::delete_theme(&pool, &custom_theme.id)
        .await
        .expect("delete theme");
    let promoted_default = themes_repo::get_default_theme(&pool)
        .await
        .expect("promoted default");
    assert_eq!(promoted_default.id, "theme_default");
}

#[tokio::test]
async fn song_importers_txt_and_json_and_media_security() {
    let pool = db::init_in_memory_db().await.expect("init memory db");
    let tmp = tempdir().expect("tempdir");

    // TXT import via file with BOM + CRLF
    let txt_path = tmp.path().join("songs.txt");
    let txt_content = "\u{feff}Kumenang-Menang\r\n\r\n[Verse 1]\r\nKumenang-menang bersama Yesus Tuhan\r\n\r\n[Chorus]\r\nHaleluya, Dia bangkit\r\n---\r\nTuhan Adalah Gembalaku\r\n\r\n[Verse 1]\r\nTuhan adalah gembalaku\r\nTakkan kekurangan aku\r\n";
    tokio::fs::write(&txt_path, txt_content)
        .await
        .expect("write txt");

    let txt_res = songs_importer::import_songs_file(&pool, &txt_path)
        .await
        .expect("import txt");
    assert_eq!(txt_res.imported_count, 2);

    // JSON import via file
    let json_path = tmp.path().join("songs.json");
    let json_content = r#"[{"title":"Sentuh Hatiku","author":"Jason","sections":[{"type":"verse","label":"Verse 1","slides":["Betapa kumencintai segala yang t'lah terjadi"]},{"type":"chorus","label":"Chorus","slides":["S'perti yang Kau ingini"]}]}]"#;
    tokio::fs::write(&json_path, json_content)
        .await
        .expect("write json");

    let json_res = songs_importer::import_songs_file(&pool, &json_path)
        .await
        .expect("import json");
    assert_eq!(json_res.imported_count, 1);

    let hits = songs_repo::search_songs_fts(&pool, "kumencintai", None)
        .await
        .expect("fts imported");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Sentuh Hatiku");

    // Media security validation
    let media_dir = tmp.path().join("media");
    let valid_png = tmp.path().join("Church Logo (2026).png");
    let mut png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png_bytes.extend_from_slice(&[0u8; 64]);
    tokio::fs::write(&valid_png, &png_bytes)
        .await
        .expect("write png");

    let imported_asset = media::import_media_asset(&media_dir, &valid_png)
        .await
        .expect("import valid png");
    assert_eq!(imported_asset.media_type, "image");
    assert_eq!(imported_asset.mime_type, "image/png");
    assert!(imported_asset.filename.ends_with("_church-logo-2026.png"));

    // Spoofed PNG magic bytes rejected
    let fake_png = tmp.path().join("spoof.png");
    tokio::fs::write(&fake_png, b"<script>alert(1)</script>")
        .await
        .expect("write fake png");
    assert!(media::import_media_asset(&media_dir, &fake_png)
        .await
        .is_err());

    // Disallowed SVG rejected
    let svg_file = tmp.path().join("vector.svg");
    tokio::fs::write(&svg_file, b"<svg xmlns='http://www.w3.org/2000/svg'></svg>")
        .await
        .expect("write svg");
    assert!(media::import_media_asset(&media_dir, &svg_file)
        .await
        .is_err());

    // Symlink escaping media_dir rejected
    #[cfg(unix)]
    {
        let outside_png = tmp.path().join("outside_secret.png");
        tokio::fs::write(&outside_png, &png_bytes)
            .await
            .expect("write outside png");
        let escape_link = media_dir.join("escape.png");
        std::os::unix::fs::symlink(&outside_png, &escape_link).expect("create symlink");

        let resolved = media::resolve_safe_media_path(&media_dir, "escape.png").await;
        assert_eq!(resolved, Err(MediaPathError::EscapesRoot));
    }

    let assets = media::list_media_assets(&media_dir)
        .await
        .expect("list media");
    assert_eq!(assets.len(), 1);
    assert_eq!(assets[0].filename, imported_asset.filename);
}

#[tokio::test]
async fn benchmark_nfr002_fts5_search_over_5000_songs_under_100ms() {
    let tmp = tempdir().expect("tempdir");
    let db_path = tmp.path().join("bench_songs.db");
    let pool = db::init_db(&db_path).await.expect("init bench db");

    // Seed 5,000 songs in a single transaction
    let mut tx = pool.begin().await.expect("begin tx");
    let now = "2026-12-20T00:00:00Z";
    for i in 0..5000usize {
        let id = format!("song_{:05}", i);
        let (title, lyrics) = if i == 3742 {
            (
                "Besar Anugerah-Mu Selamanya".to_string(),
                "Sungguh luar biasa kasih setia Tuhan melimpah di setiap musim hidupku".to_string(),
            )
        } else {
            (
                format!("Pujian Penyembahan Gereja Nomor {}", i),
                format!(
                    "Kami memuji nama Tuhan dengan segenap hati dan jiwa bait ke {} haleluya amin",
                    i
                ),
            )
        };
        let sec_id = format!("sec_{:05}", i);
        let slides_json = serde_json::to_string(&vec![&lyrics]).expect("slides json");

        sqlx::query(
            "INSERT INTO songs (id, title, full_lyrics_cache, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&title)
        .bind(&lyrics)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await
        .expect("insert song");

        sqlx::query(
            "INSERT INTO song_sections (id, song_id, section_type, label, sort_order, slides_json) VALUES (?, ?, 'verse', 'Verse 1', 0, ?)",
        )
        .bind(&sec_id)
        .bind(&id)
        .bind(&slides_json)
        .execute(&mut *tx)
        .await
        .expect("insert section");

        sqlx::query("INSERT INTO songs_fts (song_id, title, full_lyrics_cache) VALUES (?, ?, ?)")
            .bind(&id)
            .bind(&title)
            .bind(&lyrics)
            .execute(&mut *tx)
            .await
            .expect("insert fts");
    }
    tx.commit().await.expect("commit 5000 songs");

    // Benchmark title search
    let t_title = Instant::now();
    let title_hits = songs_repo::search_songs_fts(&pool, "Besar Anugerah", Some(20))
        .await
        .expect("title search");
    let title_ms = t_title.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(title_hits.len(), 1);
    assert_eq!(title_hits[0].id, "song_03742");

    // Benchmark lyric phrase search
    let t_lyric = Instant::now();
    let lyric_hits = songs_repo::search_songs_fts(&pool, "musim hidupku", Some(20))
        .await
        .expect("lyric search");
    let lyric_ms = t_lyric.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(lyric_hits.len(), 1);
    assert_eq!(lyric_hits[0].id, "song_03742");

    println!(
        "[NFR-002 BENCHMARK 5,000 SONGS] title_search={:.2}ms, lyric_search={:.2}ms",
        title_ms, lyric_ms
    );
    assert!(
        title_ms < 100.0,
        "NFR-002 violation: title search took {:.2}ms (>= 100ms)",
        title_ms
    );
    assert!(
        lyric_ms < 100.0,
        "NFR-002 violation: lyric search took {:.2}ms (>= 100ms)",
        lyric_ms
    );
}
