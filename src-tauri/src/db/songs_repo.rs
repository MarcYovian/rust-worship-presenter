use crate::db::fts::build_fts5_prefix_query;
use crate::error::{AppError, AppResult};
use crate::state::presentation::{ScheduleItemSummary, SlideEntry};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub const DEFAULT_SEARCH_LIMIT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSection {
    #[serde(default)]
    pub id: String,
    pub section_type: String,
    pub label: String,
    pub sort_order: i64,
    pub slides: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSummary {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub copyright: Option<String>,
    pub default_theme_id: Option<String>,
    pub snippet: Option<String>,
    pub section_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongDetail {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub copyright: Option<String>,
    pub default_theme_id: Option<String>,
    pub sections: Vec<SongSection>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSectionInput {
    #[serde(default)]
    pub id: Option<String>,
    pub section_type: String,
    pub label: String,
    #[serde(default)]
    pub sort_order: Option<i64>,
    pub slides: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSongInput {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub copyright: Option<String>,
    #[serde(default)]
    pub default_theme_id: Option<String>,
    pub sections: Vec<SongSectionInput>,
}

pub fn normalize_section_type(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    match lower.as_str() {
        "verse" | "bait" => "verse".to_string(),
        "pre_chorus" | "prechorus" => "pre_chorus".to_string(),
        "chorus" | "reff" | "korus" => "chorus".to_string(),
        "bridge" | "jembatan" => "bridge".to_string(),
        "ending" | "outro" | "coda" | "tag" => "ending".to_string(),
        _ => "other".to_string(),
    }
}

pub fn build_full_lyrics_cache(sections: &[SongSection]) -> String {
    sections
        .iter()
        .flat_map(|sec| sec.slides.iter())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn song_sections_to_slides(sections: &[SongSection]) -> Vec<SlideEntry> {
    let mut slides = Vec::new();
    for section in sections {
        for text in &section.slides {
            let cleaned = text.trim();
            if cleaned.is_empty() {
                continue;
            }
            let index = slides.len();
            slides.push(SlideEntry {
                index,
                section_type: section.section_type.clone(),
                section_label: section.label.clone(),
                text: cleaned.to_string(),
                reference: None,
            });
        }
    }
    slides
}

pub fn song_detail_to_schedule_item(song: &SongDetail) -> ScheduleItemSummary {
    ScheduleItemSummary {
        id: format!("song_{}", song.id),
        item_type: "song".to_string(),
        title: song.title.clone(),
        reference_id: Some(song.id.clone()),
        theme_id: song.default_theme_id.clone(),
        slides: song_sections_to_slides(&song.sections),
    }
}

fn clean_opt_string(opt: Option<String>) -> Option<String> {
    opt.and_then(|s| {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn make_excerpt(lyrics: &str) -> Option<String> {
    let normalized = lyrics.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return None;
    }
    if normalized.chars().count() <= 120 {
        Some(normalized)
    } else {
        let truncated: String = normalized.chars().take(117).collect();
        Some(format!("{}...", truncated.trim_end()))
    }
}

pub async fn list_songs(pool: &SqlitePool, limit: Option<usize>) -> AppResult<Vec<SongSummary>> {
    let limit_i64 = limit.unwrap_or(500).min(2000) as i64;

    let rows = sqlx::query(
        r#"
        SELECT
            s.id,
            s.title,
            s.author,
            s.copyright,
            s.default_theme_id,
            s.full_lyrics_cache,
            s.updated_at,
            (SELECT COUNT(*) FROM song_sections sec WHERE sec.song_id = s.id) AS section_count
        FROM songs s
        ORDER BY s.updated_at DESC, s.title ASC
        LIMIT ?
        "#,
    )
    .bind(limit_i64)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let lyrics: String = row.try_get("full_lyrics_cache")?;
        out.push(SongSummary {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            author: row.try_get("author")?,
            copyright: row.try_get("copyright")?,
            default_theme_id: row.try_get("default_theme_id")?,
            snippet: make_excerpt(&lyrics),
            section_count: row.try_get("section_count")?,
            updated_at: row.try_get("updated_at")?,
        });
    }
    Ok(out)
}

pub async fn get_song(pool: &SqlitePool, id: &str) -> AppResult<SongDetail> {
    let song_row = sqlx::query(
        r#"
        SELECT id, title, author, copyright, default_theme_id, created_at, updated_at
        FROM songs
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Song '{}' not found", id)))?;

    let section_rows = sqlx::query(
        r#"
        SELECT id, section_type, label, sort_order, slides_json
        FROM song_sections
        WHERE song_id = ?
        ORDER BY sort_order ASC
        "#,
    )
    .bind(id)
    .fetch_all(pool)
    .await?;

    let mut sections = Vec::with_capacity(section_rows.len());
    for row in section_rows {
        let slides_json: String = row.try_get("slides_json")?;
        let slides: Vec<String> = serde_json::from_str(&slides_json)?;
        sections.push(SongSection {
            id: row.try_get("id")?,
            section_type: row.try_get("section_type")?,
            label: row.try_get("label")?,
            sort_order: row.try_get("sort_order")?,
            slides,
        });
    }

    Ok(SongDetail {
        id: song_row.try_get("id")?,
        title: song_row.try_get("title")?,
        author: song_row.try_get("author")?,
        copyright: song_row.try_get("copyright")?,
        default_theme_id: song_row.try_get("default_theme_id")?,
        sections,
        created_at: song_row.try_get("created_at")?,
        updated_at: song_row.try_get("updated_at")?,
    })
}

pub async fn search_songs_fts(
    pool: &SqlitePool,
    query: &str,
    limit: Option<usize>,
) -> AppResult<Vec<SongSummary>> {
    let effective_limit = limit.unwrap_or(DEFAULT_SEARCH_LIMIT).clamp(1, 200);
    if query.trim().is_empty() {
        return list_songs(pool, Some(effective_limit)).await;
    }

    let Some(fts_expr) = build_fts5_prefix_query(query) else {
        return Ok(Vec::new());
    };

    // Apply FTS5 MATCH + LIMIT inside CTE first so bm25 & section counts only run on top N hits.
    let rows = sqlx::query(
        r#"
        WITH matched AS (
            SELECT
                song_id,
                snippet(songs_fts, 2, '', '', '...', 18) AS fts_snippet,
                bm25(songs_fts, 0.0, 5.0, 1.0) AS rank
            FROM songs_fts
            WHERE songs_fts MATCH ?
            ORDER BY rank ASC
            LIMIT ?
        )
        SELECT
            s.id,
            s.title,
            s.author,
            s.copyright,
            s.default_theme_id,
            s.full_lyrics_cache,
            s.updated_at,
            m.fts_snippet,
            (SELECT COUNT(*) FROM song_sections sec WHERE sec.song_id = s.id) AS section_count
        FROM matched m
        INNER JOIN songs s ON s.id = m.song_id
        ORDER BY m.rank ASC, s.title ASC
        "#,
    )
    .bind(&fts_expr)
    .bind(effective_limit as i64)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let fts_snippet: Option<String> = row.try_get("fts_snippet")?;
        let lyrics: String = row.try_get("full_lyrics_cache")?;
        let snippet = clean_opt_string(fts_snippet).or_else(|| make_excerpt(&lyrics));
        out.push(SongSummary {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            author: row.try_get("author")?,
            copyright: row.try_get("copyright")?,
            default_theme_id: row.try_get("default_theme_id")?,
            snippet,
            section_count: row.try_get("section_count")?,
            updated_at: row.try_get("updated_at")?,
        });
    }

    Ok(out)
}

pub async fn save_song(pool: &SqlitePool, input: SaveSongInput) -> AppResult<SongDetail> {
    let mut tx = pool.begin().await?;
    let detail = save_song_in_tx(&mut tx, input).await?;
    tx.commit().await?;
    Ok(detail)
}

pub async fn save_songs_batch(
    pool: &SqlitePool,
    inputs: Vec<SaveSongInput>,
) -> AppResult<Vec<SongDetail>> {
    let mut tx = pool.begin().await?;
    let mut results = Vec::with_capacity(inputs.len());
    for input in inputs {
        results.push(save_song_in_tx(&mut tx, input).await?);
    }
    tx.commit().await?;
    Ok(results)
}

async fn save_song_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    input: SaveSongInput,
) -> AppResult<SongDetail> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::Validation("Song title cannot be empty".into()));
    }

    let now = Utc::now().to_rfc3339();
    let song_id = clean_opt_string(input.id).unwrap_or_else(|| Uuid::new_v4().to_string());
    let author = clean_opt_string(input.author);
    let copyright = clean_opt_string(input.copyright);
    let default_theme_id = clean_opt_string(input.default_theme_id);

    let existing_created_at: Option<String> =
        sqlx::query_scalar("SELECT created_at FROM songs WHERE id = ?")
            .bind(&song_id)
            .fetch_optional(&mut **tx)
            .await?;
    let created_at = existing_created_at.unwrap_or_else(|| now.clone());

    let mut normalized_sections = Vec::with_capacity(input.sections.len());
    for (idx, sec) in input.sections.into_iter().enumerate() {
        let sec_id = clean_opt_string(sec.id).unwrap_or_else(|| Uuid::new_v4().to_string());
        let label = {
            let trimmed = sec.label.trim();
            if trimmed.is_empty() {
                format!("Section {}", idx + 1)
            } else {
                trimmed.to_string()
            }
        };
        let slides: Vec<String> = sec
            .slides
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        normalized_sections.push(SongSection {
            id: sec_id,
            section_type: normalize_section_type(&sec.section_type),
            label,
            sort_order: sec.sort_order.unwrap_or(idx as i64),
            slides,
        });
    }
    normalized_sections.sort_by_key(|s| s.sort_order);
    for (idx, sec) in normalized_sections.iter_mut().enumerate() {
        sec.sort_order = idx as i64;
    }

    let full_lyrics_cache = build_full_lyrics_cache(&normalized_sections);

    sqlx::query(
        r#"
        INSERT INTO songs (
            id, title, author, copyright, default_theme_id, full_lyrics_cache, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            author = excluded.author,
            copyright = excluded.copyright,
            default_theme_id = excluded.default_theme_id,
            full_lyrics_cache = excluded.full_lyrics_cache,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(&song_id)
    .bind(&title)
    .bind(&author)
    .bind(&copyright)
    .bind(&default_theme_id)
    .bind(&full_lyrics_cache)
    .bind(&created_at)
    .bind(&now)
    .execute(&mut **tx)
    .await?;

    sqlx::query("DELETE FROM song_sections WHERE song_id = ?")
        .bind(&song_id)
        .execute(&mut **tx)
        .await?;

    for sec in &normalized_sections {
        let slides_json = serde_json::to_string(&sec.slides)?;
        sqlx::query(
            r#"
            INSERT INTO song_sections (id, song_id, section_type, label, sort_order, slides_json)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&sec.id)
        .bind(&song_id)
        .bind(&sec.section_type)
        .bind(&sec.label)
        .bind(sec.sort_order)
        .bind(&slides_json)
        .execute(&mut **tx)
        .await?;
    }

    sqlx::query("DELETE FROM songs_fts WHERE song_id = ?")
        .bind(&song_id)
        .execute(&mut **tx)
        .await?;

    sqlx::query("INSERT INTO songs_fts (song_id, title, full_lyrics_cache) VALUES (?, ?, ?)")
        .bind(&song_id)
        .bind(&title)
        .bind(&full_lyrics_cache)
        .execute(&mut **tx)
        .await?;

    Ok(SongDetail {
        id: song_id,
        title,
        author,
        copyright,
        default_theme_id,
        sections: normalized_sections,
        created_at,
        updated_at: now,
    })
}

pub async fn delete_song(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM songs_fts WHERE song_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let result = sqlx::query("DELETE FROM songs WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Song '{}' not found", id)));
    }

    tx.commit().await?;
    Ok(())
}
