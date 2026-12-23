use crate::db::fts::build_fts5_prefix_query;
use crate::error::AppResult;
use crate::state::presentation::{ScheduleItemSummary, SlideEntry};
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub const DEFAULT_BIBLE_SEARCH_LIMIT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleVerse {
    pub id: i64,
    pub translation: String,
    pub book_number: i64,
    pub book_name: String,
    pub chapter: i64,
    pub verse: i64,
    pub text: String,
    pub reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleSearchResult {
    pub mode: String,
    pub verses: Vec<BibleVerse>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BibleVerseImportRow {
    pub translation: String,
    pub book_number: i64,
    pub book_name: String,
    pub book_aliases: String,
    pub chapter: i64,
    pub verse: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedBibleReference {
    pub book_query: String,
    pub book_number: Option<i64>,
    pub chapter: i64,
    pub verse_start: Option<i64>,
    pub verse_end: Option<i64>,
}

struct BookSpec {
    number: i64,
    name: &'static str,
    aliases: &'static [&'static str],
}

const INDONESIAN_BOOKS: &[BookSpec] = &[
    BookSpec {
        number: 1,
        name: "Kejadian",
        aliases: &["kej", "kejadian", "gen", "gn", "genesis"],
    },
    BookSpec {
        number: 2,
        name: "Keluaran",
        aliases: &["kel", "keluaran", "ex", "exo", "exodus"],
    },
    BookSpec {
        number: 3,
        name: "Imamat",
        aliases: &["im", "ima", "imamat", "lev", "leviticus"],
    },
    BookSpec {
        number: 4,
        name: "Bilangan",
        aliases: &["bil", "bilangan", "num", "numbers"],
    },
    BookSpec {
        number: 5,
        name: "Ulangan",
        aliases: &["ul", "ula", "ulangan", "deut", "deuteronomy"],
    },
    BookSpec {
        number: 6,
        name: "Yosua",
        aliases: &["yos", "yosua", "jos", "josh", "joshua"],
    },
    BookSpec {
        number: 7,
        name: "Hakim-hakim",
        aliases: &["hak", "hakim", "hakim-hakim", "judg", "judges"],
    },
    BookSpec {
        number: 8,
        name: "Rut",
        aliases: &["rut", "ruth"],
    },
    BookSpec {
        number: 9,
        name: "1 Samuel",
        aliases: &["1 sam", "1 samuel", "1sam", "1sa"],
    },
    BookSpec {
        number: 10,
        name: "2 Samuel",
        aliases: &["2 sam", "2 samuel", "2sam", "2sa"],
    },
    BookSpec {
        number: 11,
        name: "1 Raja-raja",
        aliases: &["1 raj", "1 raja", "1 raja-raja", "1raj", "1ki", "1 kings"],
    },
    BookSpec {
        number: 12,
        name: "2 Raja-raja",
        aliases: &["2 raj", "2 raja", "2 raja-raja", "2raj", "2ki", "2 kings"],
    },
    BookSpec {
        number: 13,
        name: "1 Tawarikh",
        aliases: &["1 taw", "1 tawarikh", "1taw", "1ch", "1 chron"],
    },
    BookSpec {
        number: 14,
        name: "2 Tawarikh",
        aliases: &["2 taw", "2 tawarikh", "2taw", "2ch", "2 chron"],
    },
    BookSpec {
        number: 15,
        name: "Ezra",
        aliases: &["ezr", "ezra"],
    },
    BookSpec {
        number: 16,
        name: "Nehemia",
        aliases: &["neh", "nehemia", "nehemiah"],
    },
    BookSpec {
        number: 17,
        name: "Ester",
        aliases: &["est", "ester", "esther"],
    },
    BookSpec {
        number: 18,
        name: "Ayub",
        aliases: &["ayb", "ayub", "job"],
    },
    BookSpec {
        number: 19,
        name: "Mazmur",
        aliases: &["mzm", "mz", "maz", "mazmur", "ps", "psa", "psalm", "psalms"],
    },
    BookSpec {
        number: 20,
        name: "Amsal",
        aliases: &["ams", "amsal", "prov", "pr", "proverbs"],
    },
    BookSpec {
        number: 21,
        name: "Pengkhotbah",
        aliases: &["pkh", "pengk", "pengkhotbah", "eccl", "ecclesiastes"],
    },
    BookSpec {
        number: 22,
        name: "Kidung Agung",
        aliases: &["kid", "kidung", "kidung agung", "song"],
    },
    BookSpec {
        number: 23,
        name: "Yesaya",
        aliases: &["yes", "yesaya", "isa", "is", "isaiah"],
    },
    BookSpec {
        number: 24,
        name: "Yeremia",
        aliases: &["yer", "yeremia", "jer", "jeremiah"],
    },
    BookSpec {
        number: 25,
        name: "Ratapan",
        aliases: &["rat", "ratapan", "lam", "lamentations"],
    },
    BookSpec {
        number: 26,
        name: "Yehezkiel",
        aliases: &["yeh", "yehezkiel", "ezek", "ezekiel"],
    },
    BookSpec {
        number: 27,
        name: "Daniel",
        aliases: &["dan", "daniel"],
    },
    BookSpec {
        number: 28,
        name: "Hosea",
        aliases: &["hos", "hosea"],
    },
    BookSpec {
        number: 29,
        name: "Yoel",
        aliases: &["yl", "yoel", "joel"],
    },
    BookSpec {
        number: 30,
        name: "Amos",
        aliases: &["am", "amos"],
    },
    BookSpec {
        number: 31,
        name: "Obaja",
        aliases: &["ob", "oba", "obaja", "obadiah"],
    },
    BookSpec {
        number: 32,
        name: "Yunus",
        aliases: &["yun", "yunus", "jon", "jonah"],
    },
    BookSpec {
        number: 33,
        name: "Mikha",
        aliases: &["mi", "mik", "mikha", "mic", "micah"],
    },
    BookSpec {
        number: 34,
        name: "Nahum",
        aliases: &["nah", "nahum"],
    },
    BookSpec {
        number: 35,
        name: "Habakuk",
        aliases: &["hab", "habakuk", "habakkuk"],
    },
    BookSpec {
        number: 36,
        name: "Zefanya",
        aliases: &["zef", "zefanya", "zeph", "zephaniah"],
    },
    BookSpec {
        number: 37,
        name: "Hagai",
        aliases: &["hag", "hagai", "haggai"],
    },
    BookSpec {
        number: 38,
        name: "Zakharia",
        aliases: &["zak", "zakharia", "zech", "zechariah"],
    },
    BookSpec {
        number: 39,
        name: "Maleakhi",
        aliases: &["mal", "maleakhi", "malachi"],
    },
    BookSpec {
        number: 40,
        name: "Matius",
        aliases: &["mat", "mt", "matt", "matius", "matthew"],
    },
    BookSpec {
        number: 41,
        name: "Markus",
        aliases: &["mrk", "mar", "mk", "markus", "mark"],
    },
    BookSpec {
        number: 42,
        name: "Lukas",
        aliases: &["luk", "lk", "lukas", "luke"],
    },
    BookSpec {
        number: 43,
        name: "Yohanes",
        aliases: &["yoh", "joh", "jn", "yohanes", "john"],
    },
    BookSpec {
        number: 44,
        name: "Kisah Para Rasul",
        aliases: &["kis", "kpr", "kisah", "kisah para rasul", "acts"],
    },
    BookSpec {
        number: 45,
        name: "Roma",
        aliases: &["rm", "rom", "roma", "romans"],
    },
    BookSpec {
        number: 46,
        name: "1 Korintus",
        aliases: &[
            "1 kor",
            "1 korintus",
            "1kor",
            "1co",
            "1 cor",
            "1 corinthians",
        ],
    },
    BookSpec {
        number: 47,
        name: "2 Korintus",
        aliases: &[
            "2 kor",
            "2 korintus",
            "2kor",
            "2co",
            "2 cor",
            "2 corinthians",
        ],
    },
    BookSpec {
        number: 48,
        name: "Galatia",
        aliases: &["gal", "galatia", "galatians"],
    },
    BookSpec {
        number: 49,
        name: "Efesus",
        aliases: &["ef", "efe", "efesus", "eph", "ephesians"],
    },
    BookSpec {
        number: 50,
        name: "Filipi",
        aliases: &["flp", "fil", "filipi", "php", "phil", "philippians"],
    },
    BookSpec {
        number: 51,
        name: "Kolose",
        aliases: &["kol", "kolose", "col", "colossians"],
    },
    BookSpec {
        number: 52,
        name: "1 Tesalonika",
        aliases: &["1 tes", "1 tesalonika", "1tes", "1th", "1 thess"],
    },
    BookSpec {
        number: 53,
        name: "2 Tesalonika",
        aliases: &["2 tes", "2 tesalonika", "2tes", "2th", "2 thess"],
    },
    BookSpec {
        number: 54,
        name: "1 Timotius",
        aliases: &["1 tim", "1 timotius", "1tim", "1ti", "1 timothy"],
    },
    BookSpec {
        number: 55,
        name: "2 Timotius",
        aliases: &["2 tim", "2 timotius", "2tim", "2ti", "2 timothy"],
    },
    BookSpec {
        number: 56,
        name: "Titus",
        aliases: &["tit", "titus"],
    },
    BookSpec {
        number: 57,
        name: "Filemon",
        aliases: &["flm", "filemon", "phm", "philemon"],
    },
    BookSpec {
        number: 58,
        name: "Ibrani",
        aliases: &["ibr", "ibrani", "heb", "hebrews"],
    },
    BookSpec {
        number: 59,
        name: "Yakobus",
        aliases: &["yak", "yakobus", "jas", "james"],
    },
    BookSpec {
        number: 60,
        name: "1 Petrus",
        aliases: &[
            "1 ptr", "1 pet", "1 petrus", "1ptr", "1pet", "1pe", "1 peter",
        ],
    },
    BookSpec {
        number: 61,
        name: "2 Petrus",
        aliases: &[
            "2 ptr", "2 pet", "2 petrus", "2ptr", "2pet", "2pe", "2 peter",
        ],
    },
    BookSpec {
        number: 62,
        name: "1 Yohanes",
        aliases: &["1 yoh", "1 yohanes", "1yoh", "1jn", "1 john"],
    },
    BookSpec {
        number: 63,
        name: "2 Yohanes",
        aliases: &["2 yoh", "2 yohanes", "2yoh", "2jn", "2 john"],
    },
    BookSpec {
        number: 64,
        name: "3 Yohanes",
        aliases: &["3 yoh", "3 yohanes", "3yoh", "3jn", "3 john"],
    },
    BookSpec {
        number: 65,
        name: "Yudas",
        aliases: &["yud", "yudas", "jude"],
    },
    BookSpec {
        number: 66,
        name: "Wahyu",
        aliases: &["why", "wah", "wahyu", "rev", "revelation"],
    },
];

pub fn normalize_book_token(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('.').to_ascii_lowercase();
    let mut normalized = String::with_capacity(trimmed.len() + 1);

    let mut chars = trimmed.chars().peekable();
    // Normalize attached leading book numbers such as "1kor" -> "1 kor", "2tim" -> "2 tim"
    if let Some(&first) = chars.peek() {
        if matches!(first, '1' | '2' | '3') {
            normalized.push(first);
            chars.next();
            if let Some(&next) = chars.peek() {
                if next.is_alphabetic() {
                    normalized.push(' ');
                }
            }
        }
    }

    let mut prev_space = false;
    for ch in chars {
        if ch.is_whitespace() {
            if !prev_space && !normalized.is_empty() {
                normalized.push(' ');
                prev_space = true;
            }
        } else {
            normalized.push(ch);
            prev_space = false;
        }
    }
    normalized.trim().to_string()
}

pub fn lookup_canonical_book(raw: &str) -> Option<(i64, &'static str)> {
    let norm = normalize_book_token(raw);
    if norm.is_empty() {
        return None;
    }

    // Exact match against canonical name or aliases first
    for book in INDONESIAN_BOOKS {
        if book.name.eq_ignore_ascii_case(&norm) || book.aliases.iter().any(|a| *a == norm) {
            return Some((book.number, book.name));
        }
    }

    // Prefix match (only if unambiguous and >= 3 chars)
    if norm.len() >= 3 {
        let mut matches = INDONESIAN_BOOKS
            .iter()
            .filter(|b| b.name.to_ascii_lowercase().starts_with(&norm));
        if let Some(first) = matches.next() {
            if matches.next().is_none() {
                return Some((first.number, first.name));
            }
        }
    }

    None
}

/// Parses Indonesian Bible references such as:
/// - `Yoh 3:16`
/// - `Yohanes 3:16-18`
/// - `1 Kor 13:4-7`
/// - `1Kor 13:4`
/// - `Kej 1:1-3`
/// - `Mzm 23`
pub fn parse_bible_reference(input: &str) -> Option<ParsedBibleReference> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Collapse optional spaces around ':' and '-' in the reference suffix
    let compact_ops = trimmed
        .replace(" : ", ":")
        .replace(": ", ":")
        .replace(" :", ":")
        .replace(" - ", "-")
        .replace("- ", "-")
        .replace(" -", "-")
        .replace('–', "-");

    // Split off the trailing chapter[:verse[-end]] token
    let last_ws = compact_ops.rfind(char::is_whitespace)?;
    let book_raw = compact_ops[..last_ws].trim();
    let num_part = compact_ops[last_ws + 1..].trim();

    if book_raw.is_empty() || num_part.is_empty() {
        return None;
    }

    let (chapter, verse_start, verse_end) = if let Some((ch_str, v_part)) = num_part
        .split_once(':')
        .or_else(|| num_part.split_once('.'))
    {
        let chapter: i64 = ch_str.parse().ok()?;
        if chapter <= 0 {
            return None;
        }
        if let Some((start_str, end_str)) = v_part.split_once('-') {
            let start: i64 = start_str.parse().ok()?;
            let end: i64 = end_str.parse().ok()?;
            if start <= 0 || end < start {
                return None;
            }
            (chapter, Some(start), Some(end))
        } else {
            let verse: i64 = v_part.parse().ok()?;
            if verse <= 0 {
                return None;
            }
            (chapter, Some(verse), Some(verse))
        }
    } else {
        let chapter: i64 = num_part.parse().ok()?;
        if chapter <= 0 {
            return None;
        }
        (chapter, None, None)
    };

    let book_query = normalize_book_token(book_raw);
    if book_query.is_empty() {
        return None;
    }

    let book_number = lookup_canonical_book(&book_query).map(|(n, _)| n);

    Some(ParsedBibleReference {
        book_query,
        book_number,
        chapter,
        verse_start,
        verse_end,
    })
}

fn row_to_verse(row: &sqlx::sqlite::SqliteRow) -> AppResult<BibleVerse> {
    let translation: String = row.try_get("translation")?;
    let book_name: String = row.try_get("book_name")?;
    let chapter: i64 = row.try_get("chapter")?;
    let verse: i64 = row.try_get("verse")?;
    let reference = format!("{} {}:{} ({})", book_name, chapter, verse, translation);

    Ok(BibleVerse {
        id: row.try_get("id")?,
        translation,
        book_number: row.try_get("book_number")?,
        book_name,
        chapter,
        verse,
        text: row.try_get("text")?,
        reference,
    })
}

pub fn verses_to_schedule_item(verses: &[BibleVerse]) -> ScheduleItemSummary {
    let title = match (verses.first(), verses.last()) {
        (Some(first), Some(last)) if first.id == last.id => first.reference.clone(),
        (Some(first), Some(last))
            if first.book_name == last.book_name && first.chapter == last.chapter =>
        {
            format!(
                "{} {}:{}-{} ({})",
                first.book_name, first.chapter, first.verse, last.verse, first.translation
            )
        }
        (Some(first), Some(last)) => format!("{} - {}", first.reference, last.reference),
        _ => "Alkitab".to_string(),
    };

    let slides = verses
        .iter()
        .enumerate()
        .map(|(idx, v)| SlideEntry {
            index: idx,
            section_type: "other".to_string(),
            section_label: format!("{} {}:{}", v.book_name, v.chapter, v.verse),
            text: v.text.clone(),
            reference: Some(v.reference.clone()),
        })
        .collect();

    ScheduleItemSummary {
        id: format!("bible_{}", Uuid::new_v4().simple()),
        item_type: "bible".to_string(),
        title,
        reference_id: None,
        theme_id: None,
        slides,
    }
}

pub async fn search_bible(
    pool: &SqlitePool,
    query: &str,
    limit: Option<usize>,
) -> AppResult<BibleSearchResult> {
    let effective_limit = limit.unwrap_or(DEFAULT_BIBLE_SEARCH_LIMIT).clamp(1, 200);
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(BibleSearchResult {
            mode: "keyword".to_string(),
            verses: Vec::new(),
        });
    }

    if let Some(parsed) = parse_bible_reference(trimmed) {
        let verses = query_by_reference(pool, &parsed, effective_limit).await?;
        if !verses.is_empty() || parsed.book_number.is_some() {
            return Ok(BibleSearchResult {
                mode: "reference".to_string(),
                verses,
            });
        }
    }

    let Some(fts_expr) = build_fts5_prefix_query(trimmed) else {
        return Ok(BibleSearchResult {
            mode: "keyword".to_string(),
            verses: Vec::new(),
        });
    };

    let rows = sqlx::query(
        r#"
        WITH matched AS (
            SELECT
                verse_id,
                bm25(bible_verses_fts) AS rank
            FROM bible_verses_fts
            WHERE bible_verses_fts MATCH ?
            ORDER BY rank ASC
            LIMIT ?
        )
        SELECT
            v.id, v.translation, v.book_number, v.book_name, v.chapter, v.verse, v.text
        FROM matched m
        INNER JOIN bible_verses v ON v.id = m.verse_id
        ORDER BY m.rank ASC, v.book_number ASC, v.chapter ASC, v.verse ASC
        "#,
    )
    .bind(&fts_expr)
    .bind(effective_limit as i64)
    .fetch_all(pool)
    .await?;

    let verses = rows
        .iter()
        .map(row_to_verse)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(BibleSearchResult {
        mode: "keyword".to_string(),
        verses,
    })
}

async fn query_by_reference(
    pool: &SqlitePool,
    parsed: &ParsedBibleReference,
    limit: usize,
) -> AppResult<Vec<BibleVerse>> {
    let v_start = parsed.verse_start.unwrap_or(1);
    let v_end = parsed.verse_end.unwrap_or(i64::MAX);

    if let Some(book_num) = parsed.book_number {
        let rows = sqlx::query(
            r#"
            SELECT id, translation, book_number, book_name, chapter, verse, text
            FROM bible_verses
            WHERE book_number = ? AND chapter = ? AND verse >= ? AND verse <= ?
            ORDER BY chapter ASC, verse ASC
            LIMIT ?
            "#,
        )
        .bind(book_num)
        .bind(parsed.chapter)
        .bind(v_start)
        .bind(v_end)
        .bind(limit as i64)
        .fetch_all(pool)
        .await?;

        return rows.iter().map(row_to_verse).collect();
    }

    // Fallback for custom aliases stored in DB `book_aliases`
    let alias_pattern = format!("%,{},%", parsed.book_query);
    let rows = sqlx::query(
        r#"
        SELECT id, translation, book_number, book_name, chapter, verse, text
        FROM bible_verses
        WHERE (
            LOWER(book_name) = ?
            OR LOWER(',' || REPLACE(book_aliases, ' ', '') || ',') LIKE ?
        )
          AND chapter = ?
          AND verse >= ?
          AND verse <= ?
        ORDER BY chapter ASC, verse ASC
        LIMIT ?
        "#,
    )
    .bind(&parsed.book_query)
    .bind(alias_pattern.replace(' ', ""))
    .bind(parsed.chapter)
    .bind(v_start)
    .bind(v_end)
    .bind(limit as i64)
    .fetch_all(pool)
    .await?;

    rows.iter().map(row_to_verse).collect()
}

/// Inserts or updates a batch of Bible verses and updates `bible_verses_fts` atomically.
pub async fn upsert_bible_verses(
    pool: &SqlitePool,
    verses: &[BibleVerseImportRow],
) -> AppResult<usize> {
    if verses.is_empty() {
        return Ok(0);
    }

    let mut tx = pool.begin().await?;
    for row in verses {
        sqlx::query(
            r#"
            INSERT INTO bible_verses (
                translation, book_number, book_name, book_aliases, chapter, verse, text
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(translation, book_number, chapter, verse) DO UPDATE SET
                book_name = excluded.book_name,
                book_aliases = excluded.book_aliases,
                text = excluded.text
            "#,
        )
        .bind(&row.translation)
        .bind(row.book_number)
        .bind(&row.book_name)
        .bind(&row.book_aliases)
        .bind(row.chapter)
        .bind(row.verse)
        .bind(&row.text)
        .execute(&mut *tx)
        .await?;

        let verse_id: i64 = sqlx::query_scalar(
            r#"
            SELECT id FROM bible_verses
            WHERE translation = ? AND book_number = ? AND chapter = ? AND verse = ?
            "#,
        )
        .bind(&row.translation)
        .bind(row.book_number)
        .bind(row.chapter)
        .bind(row.verse)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM bible_verses_fts WHERE verse_id = ?")
            .bind(verse_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO bible_verses_fts (verse_id, book_name, text) VALUES (?, ?, ?)")
            .bind(verse_id)
            .bind(&row.book_name)
            .bind(&row.text)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(verses.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_indonesian_bible_references_and_aliases() {
        let p1 = parse_bible_reference("Yoh 3:16").expect("Yoh 3:16");
        assert_eq!(p1.book_number, Some(43));
        assert_eq!(p1.chapter, 3);
        assert_eq!(p1.verse_start, Some(16));
        assert_eq!(p1.verse_end, Some(16));

        let p2 = parse_bible_reference("Yohanes 3:16-18").expect("Yohanes 3:16-18");
        assert_eq!(p2.book_number, Some(43));
        assert_eq!(p2.chapter, 3);
        assert_eq!(p2.verse_start, Some(16));
        assert_eq!(p2.verse_end, Some(18));

        let p3 = parse_bible_reference("1 Kor 13:4-7").expect("1 Kor 13:4-7");
        assert_eq!(p3.book_number, Some(46));
        assert_eq!(p3.chapter, 13);
        assert_eq!(p3.verse_start, Some(4));
        assert_eq!(p3.verse_end, Some(7));

        let p4 = parse_bible_reference("1Kor 13:4").expect("1Kor 13:4");
        assert_eq!(p4.book_number, Some(46));
        assert_eq!(p4.chapter, 13);
        assert_eq!(p4.verse_start, Some(4));
        assert_eq!(p4.verse_end, Some(4));

        let p5 = parse_bible_reference("Kej 1:1-3").expect("Kej 1:1-3");
        assert_eq!(p5.book_number, Some(1));
        assert_eq!(p5.chapter, 1);
        assert_eq!(p5.verse_start, Some(1));
        assert_eq!(p5.verse_end, Some(3));

        let p6 = parse_bible_reference("Mzm 23:1").expect("Mzm 23:1");
        assert_eq!(p6.book_number, Some(19));
        assert_eq!(p6.chapter, 23);
        assert_eq!(p6.verse_start, Some(1));

        assert!(parse_bible_reference("kasih karunia Allah").is_none());
    }
}
