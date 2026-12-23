use rust_worship_presenter_lib::db;
use rust_worship_presenter_lib::db::bible_repo;
use rust_worship_presenter_lib::importers::bible_importer;
use std::time::Instant;
use tempfile::tempdir;

#[tokio::test]
async fn bible_reference_parser_and_json_txt_importers() {
    let pool = db::init_in_memory_db().await.expect("init memory db");
    let tmp = tempdir().expect("tempdir");

    // Import JSON (data-model.md 4.3)
    let json_path = tmp.path().join("bible_tb.json");
    let json_payload = r#"{
      "translation": "TB",
      "verses": [
        {
          "bookNumber": 43,
          "bookName": "Yohanes",
          "bookAliases": "Yoh,Joh,Jn",
          "chapter": 3,
          "verse": 16,
          "text": "Karena begitu besar kasih Allah akan dunia ini, sehingga Ia telah mengaruniakan Anak-Nya yang tunggal."
        },
        {
          "bookNumber": 43,
          "bookName": "Yohanes",
          "bookAliases": "Yoh,Joh,Jn",
          "chapter": 3,
          "verse": 17,
          "text": "Sebab Allah mengutus Anak-Nya ke dalam dunia bukan untuk menghakimi dunia, melainkan untuk menyelamatkannya oleh Dia."
        },
        {
          "bookNumber": 43,
          "bookName": "Yohanes",
          "bookAliases": "Yoh,Joh,Jn",
          "chapter": 3,
          "verse": 18,
          "text": "Barangsiapa percaya kepada-Nya, ia tidak akan dihukum."
        }
      ]
    }"#;
    tokio::fs::write(&json_path, json_payload)
        .await
        .expect("write bible json");

    let json_res = bible_importer::import_bible_file(&pool, &json_path)
        .await
        .expect("import bible json");
    assert_eq!(json_res.translation, "TB");
    assert_eq!(json_res.imported_count, 3);

    // Import TXT
    let txt_path = tmp.path().join("bible_more.txt");
    let txt_payload = "# translation: TB\n1 Korintus 13:4 Kasih itu sabar; kasih itu murah hati; ia tidak cemburu.\n1 Korintus 13:5 Ia tidak melakukan yang tidak sopan dan tidak mencari keuntungan diri sendiri.\nKejadian 1:1 Pada mulanya Allah menciptakan langit dan bumi.\nMazmur 23:1 TUHAN adalah gembalaku, takkan kekurangan aku.\n";
    tokio::fs::write(&txt_path, txt_payload)
        .await
        .expect("write bible txt");

    let txt_res = bible_importer::import_bible_file(&pool, &txt_path)
        .await
        .expect("import bible txt");
    assert_eq!(txt_res.imported_count, 4);

    // Reference searches with abbreviations, ranges, and numbered books
    let r1 = bible_repo::search_bible(&pool, "Yoh 3:16", None)
        .await
        .expect("Yoh 3:16");
    assert_eq!(r1.mode, "reference");
    assert_eq!(r1.verses.len(), 1);
    assert_eq!(r1.verses[0].reference, "Yohanes 3:16 (TB)");

    let r2 = bible_repo::search_bible(&pool, "Yohanes 3:16-18", None)
        .await
        .expect("Yohanes 3:16-18");
    assert_eq!(r2.mode, "reference");
    assert_eq!(r2.verses.len(), 3);

    let r3 = bible_repo::search_bible(&pool, "1 Kor 13:4-5", None)
        .await
        .expect("1 Kor 13:4-5");
    assert_eq!(r3.mode, "reference");
    assert_eq!(r3.verses.len(), 2);

    let r4 = bible_repo::search_bible(&pool, "1Kor 13:4", None)
        .await
        .expect("1Kor 13:4");
    assert_eq!(r4.mode, "reference");
    assert_eq!(r4.verses.len(), 1);

    let r5 = bible_repo::search_bible(&pool, "Kej 1:1", None)
        .await
        .expect("Kej 1:1");
    assert_eq!(r5.verses.len(), 1);

    let r6 = bible_repo::search_bible(&pool, "Mzm 23:1", None)
        .await
        .expect("Mzm 23:1");
    assert_eq!(r6.verses.len(), 1);

    // FTS5 keyword search
    let kw = bible_repo::search_bible(&pool, "menciptakan langit", None)
        .await
        .expect("keyword search");
    assert_eq!(kw.mode, "keyword");
    assert_eq!(kw.verses.len(), 1);
    assert_eq!(kw.verses[0].book_name, "Kejadian");

    // Hostile FTS5 syntax does not error
    let hostile = bible_repo::search_bible(&pool, "NOT (kasih:1) * \"unclosed OR", None)
        .await
        .expect("hostile bible query");
    assert_eq!(hostile.mode, "keyword");

    // ScheduleItem projection helper preserves verse references
    let item = bible_repo::verses_to_schedule_item(&r2.verses);
    assert_eq!(item.item_type, "bible");
    assert_eq!(item.title, "Yohanes 3:16-18 (TB)");
    assert_eq!(item.slides.len(), 3);
    assert_eq!(
        item.slides[0].reference.as_deref(),
        Some("Yohanes 3:16 (TB)")
    );
}

#[tokio::test]
async fn benchmark_nfr002_bible_search_over_31102_verses_under_100ms() {
    let tmp = tempdir().expect("tempdir");
    let db_path = tmp.path().join("bench_bible.db");
    let pool = db::init_db(&db_path).await.expect("init bible bench db");

    // Seed full Bible scale: 31,102 verses into bible_verses + bible_verses_fts
    let mut tx = pool.begin().await.expect("begin tx");
    let mut total = 0usize;
    'outer: for book in 1..=66i64 {
        let book_name = match book {
            1 => "Kejadian",
            19 => "Mazmur",
            43 => "Yohanes",
            46 => "1 Korintus",
            _ => "Kitab",
        };
        let book_label = if book_name == "Kitab" {
            format!("Kitab {}", book)
        } else {
            book_name.to_string()
        };

        for chapter in 1..=20i64 {
            for verse in 1..=25i64 {
                if total >= 31_102 {
                    break 'outer;
                }
                let text = if book == 43 && chapter == 3 && verse == 16 {
                    "Karena begitu besar kasih Allah akan dunia ini sehingga Ia mengaruniakan Anak-Nya yang tunggal".to_string()
                } else if book == 46 && chapter == 13 && verse == 4 {
                    "Kasih itu sabar; kasih itu murah hati; ia tidak cemburu dan tidak memegahkan diri".to_string()
                } else if book == 19 && chapter == 23 && verse == 1 {
                    "TUHAN adalah gembalaku yang baik, takkan kekurangan aku sepanjang umur hidupku"
                        .to_string()
                } else {
                    format!(
                        "Firman Tuhan untuk umat-Nya pada pasal {} ayat {} sebagai pelita bagi kakiku",
                        chapter, verse
                    )
                };

                let res = sqlx::query(
                    "INSERT INTO bible_verses (translation, book_number, book_name, book_aliases, chapter, verse, text) VALUES ('TB', ?, ?, '', ?, ?, ?)",
                )
                .bind(book)
                .bind(&book_label)
                .bind(chapter)
                .bind(verse)
                .bind(&text)
                .execute(&mut *tx)
                .await
                .expect("insert verse");

                let verse_id = res.last_insert_rowid();
                sqlx::query(
                    "INSERT INTO bible_verses_fts (verse_id, book_name, text) VALUES (?, ?, ?)",
                )
                .bind(verse_id)
                .bind(&book_label)
                .bind(&text)
                .execute(&mut *tx)
                .await
                .expect("insert bible fts");

                total += 1;
            }
        }
    }
    tx.commit().await.expect("commit 31,102 verses");
    assert_eq!(total, 31_102);

    // Benchmark reference query
    let t_ref = Instant::now();
    let ref_res = bible_repo::search_bible(&pool, "Yoh 3:16", Some(10))
        .await
        .expect("ref search");
    let ref_ms = t_ref.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(ref_res.mode, "reference");
    assert_eq!(ref_res.verses.len(), 1);

    // Benchmark FTS5 keyword query
    let t_kw = Instant::now();
    let kw_res = bible_repo::search_bible(&pool, "mengaruniakan Anak", Some(20))
        .await
        .expect("kw search");
    let kw_ms = t_kw.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(kw_res.mode, "keyword");
    assert_eq!(kw_res.verses.len(), 1);
    assert_eq!(kw_res.verses[0].reference, "Yohanes 3:16 (TB)");

    println!(
        "[NFR-002 BENCHMARK 31,102 BIBLE VERSES] reference_search={:.2}ms, fts5_keyword_search={:.2}ms",
        ref_ms, kw_ms
    );
    assert!(
        ref_ms < 100.0,
        "NFR-002 violation: Bible reference search took {:.2}ms >= 100ms",
        ref_ms
    );
    assert!(
        kw_ms < 100.0,
        "NFR-002 violation: Bible FTS5 keyword search took {:.2}ms >= 100ms",
        kw_ms
    );
}
