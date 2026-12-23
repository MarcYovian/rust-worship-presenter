use crate::db::bible_repo::{lookup_canonical_book, upsert_bible_verses, BibleVerseImportRow};
use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportBibleResult {
    pub translation: String,
    pub imported_count: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsonBibleVerse {
    #[serde(default)]
    book_number: i64,
    book_name: String,
    #[serde(default)]
    book_aliases: String,
    chapter: i64,
    verse: i64,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsonBiblePayload {
    #[serde(default = "default_translation")]
    translation: String,
    verses: Vec<JsonBibleVerse>,
}

fn default_translation() -> String {
    "TB".to_string()
}

fn normalize_text(raw: &str) -> String {
    raw.trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

/// Parses structured Indonesian Bible JSON matching `data-model.md` Section 4.3.
pub fn parse_bible_json(content: &str) -> AppResult<(String, Vec<BibleVerseImportRow>)> {
    let cleaned = normalize_text(content);
    let payload: JsonBiblePayload = serde_json::from_str(cleaned.trim())
        .map_err(|e| AppError::Import(format!("Invalid Bible JSON payload: {}", e)))?;

    let translation = if payload.translation.trim().is_empty() {
        "TB".to_string()
    } else {
        payload.translation.trim().to_string()
    };

    let mut rows = Vec::with_capacity(payload.verses.len());
    for v in payload.verses {
        let text = v.text.trim().to_string();
        if text.is_empty() || v.chapter <= 0 || v.verse <= 0 {
            continue;
        }
        let book_name_trimmed = v.book_name.trim();
        let (book_number, book_name) = if v.book_number > 0 {
            (v.book_number, book_name_trimmed.to_string())
        } else if let Some((num, canonical)) = lookup_canonical_book(book_name_trimmed) {
            (num, canonical.to_string())
        } else {
            return Err(AppError::Import(format!(
                "Unknown Bible book '{}' without bookNumber",
                book_name_trimmed
            )));
        };

        rows.push(BibleVerseImportRow {
            translation: translation.clone(),
            book_number,
            book_name,
            book_aliases: v.book_aliases.trim().to_string(),
            chapter: v.chapter,
            verse: v.verse,
            text,
        });
    }

    if rows.is_empty() {
        return Err(AppError::Import(
            "No valid Bible verses found in JSON".into(),
        ));
    }

    Ok((translation, rows))
}

/// Parses simple line-oriented Bible TXT format (`Book Chapter:Verse Text`).
/// Supports numbered books (`1 Korintus 13:4 Kasih itu sabar...`) and optional `# translation: TB` header.
pub fn parse_bible_txt(content: &str) -> AppResult<(String, Vec<BibleVerseImportRow>)> {
    let cleaned = normalize_text(content);
    let mut translation = "TB".to_string();
    let mut rows = Vec::new();

    for (line_idx, raw_line) in cleaned.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            if let Some(tr) = comment
                .trim()
                .strip_prefix("translation:")
                .or_else(|| comment.trim().strip_prefix("Translation:"))
            {
                let tr_clean = tr.trim();
                if !tr_clean.is_empty() {
                    translation = tr_clean.to_string();
                }
            }
            continue;
        }

        // Find the first token containing `chapter:verse`
        let mut found_ref: Option<(usize, usize, i64, i64)> = None;
        let mut byte_pos = 0usize;
        for token in line.split_whitespace() {
            if let Some(start) = line[byte_pos..].find(token) {
                let abs_start = byte_pos + start;
                let abs_end = abs_start + token.len();
                byte_pos = abs_end;

                if let Some((ch_str, v_str)) = token.split_once(':') {
                    if let (Ok(ch), Ok(v)) = (ch_str.parse::<i64>(), v_str.parse::<i64>()) {
                        if ch > 0 && v > 0 && abs_start > 0 {
                            found_ref = Some((abs_start, abs_end, ch, v));
                            break;
                        }
                    }
                }
            }
        }

        let Some((ref_start, ref_end, chapter, verse)) = found_ref else {
            return Err(AppError::Import(format!(
                "Invalid Bible TXT format on line {}: expected 'Book Chapter:Verse Text'",
                line_idx + 1
            )));
        };

        let book_raw = line[..ref_start].trim();
        let text = line[ref_end..].trim();
        if book_raw.is_empty() || text.is_empty() {
            return Err(AppError::Import(format!(
                "Incomplete Bible verse on line {}",
                line_idx + 1
            )));
        }

        let (book_number, book_name) = lookup_canonical_book(book_raw).ok_or_else(|| {
            AppError::Import(format!(
                "Unrecognized Indonesian Bible book '{}' on line {}",
                book_raw,
                line_idx + 1
            ))
        })?;

        rows.push(BibleVerseImportRow {
            translation: translation.clone(),
            book_number,
            book_name: book_name.to_string(),
            book_aliases: String::new(),
            chapter,
            verse,
            text: text.to_string(),
        });
    }

    if rows.is_empty() {
        return Err(AppError::Import(
            "No valid Bible verses found in TXT".into(),
        ));
    }

    Ok((translation, rows))
}

pub async fn import_bible_content(
    pool: &SqlitePool,
    content: &str,
    format: &str,
) -> AppResult<ImportBibleResult> {
    let (translation, rows) = match format.trim().to_ascii_lowercase().as_str() {
        "json" => parse_bible_json(content)?,
        "txt" | "text" => parse_bible_txt(content)?,
        other => {
            return Err(AppError::Import(format!(
                "Unsupported Bible import format '{}'. Allowed: json, txt",
                other
            )))
        }
    };

    let imported_count = upsert_bible_verses(pool, &rows).await?;
    Ok(ImportBibleResult {
        translation,
        imported_count,
    })
}

pub async fn import_bible_file(
    pool: &SqlitePool,
    file_path: &Path,
) -> AppResult<ImportBibleResult> {
    let ext = file_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let format = match ext.as_str() {
        "json" => "json",
        "txt" => "txt",
        _ => {
            return Err(AppError::Import(format!(
                "Unsupported Bible file extension '.{}'. Expected .json or .txt",
                ext
            )))
        }
    };

    let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
        AppError::Import(format!(
            "Failed to read Bible file '{}': {}",
            file_path.display(),
            e
        ))
    })?;

    import_bible_content(pool, &content, format).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bible_txt_and_json() {
        let txt = "# translation: TB\nYohanes 3:16 Karena begitu besar kasih Allah akan dunia ini\n1 Korintus 13:4 Kasih itu sabar; kasih itu murah hati\n";
        let (tr, rows) = parse_bible_txt(txt).expect("parse bible txt");
        assert_eq!(tr, "TB");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].book_number, 43);
        assert_eq!(rows[1].book_number, 46);

        let json = r#"{"translation":"TB","verses":[{"bookNumber":43,"bookName":"Yohanes","bookAliases":"Yoh,Joh,Jn","chapter":3,"verse":16,"text":"Karena begitu besar kasih Allah"}]}"#;
        let (tr2, rows2) = parse_bible_json(json).expect("parse bible json");
        assert_eq!(tr2, "TB");
        assert_eq!(rows2.len(), 1);
        assert_eq!(rows2[0].book_aliases, "Yoh,Joh,Jn");
    }
}
