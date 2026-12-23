use crate::db::songs_repo::{song_sections_to_slides, SongSection};
use crate::error::{AppError, AppResult};
use crate::state::presentation::{ScheduleDetail, ScheduleItemSummary, SlideEntry};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleListItem {
    pub id: String,
    pub name: String,
    pub service_date: Option<String>,
    pub item_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveScheduleItemInput {
    #[serde(default)]
    pub id: Option<String>,
    pub item_type: String,
    pub title: String,
    #[serde(default)]
    pub reference_id: Option<String>,
    #[serde(default)]
    pub theme_id: Option<String>,
    #[serde(default)]
    pub slides: Vec<SlideEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveScheduleInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub service_date: Option<String>,
    pub items: Vec<SaveScheduleItemInput>,
}

fn clean_opt(opt: Option<String>) -> Option<String> {
    opt.and_then(|s| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    })
}

fn validate_item_type(raw: &str) -> AppResult<String> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "song" | "bible" | "announcement" => Ok(lower),
        _ => Err(AppError::Validation(format!(
            "Unsupported schedule item type '{}'. Allowed: song, bible, announcement",
            raw
        ))),
    }
}

fn reindex_slides(mut slides: Vec<SlideEntry>) -> Vec<SlideEntry> {
    for (idx, slide) in slides.iter_mut().enumerate() {
        slide.index = idx;
    }
    slides
}

async fn load_song_slides_if_exists(
    executor: &mut sqlx::SqliteConnection,
    song_id: &str,
) -> AppResult<Option<Vec<SlideEntry>>> {
    let rows = sqlx::query(
        r#"
        SELECT id, section_type, label, sort_order, slides_json
        FROM song_sections
        WHERE song_id = ?
        ORDER BY sort_order ASC
        "#,
    )
    .bind(song_id)
    .fetch_all(&mut *executor)
    .await?;

    if rows.is_empty() {
        return Ok(None);
    }

    let mut sections = Vec::with_capacity(rows.len());
    for row in rows {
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

    Ok(Some(song_sections_to_slides(&sections)))
}

pub async fn list_schedules(pool: &SqlitePool) -> AppResult<Vec<ScheduleListItem>> {
    let rows = sqlx::query(
        r#"
        SELECT
            sc.id,
            sc.name,
            sc.service_date,
            sc.updated_at,
            (SELECT COUNT(*) FROM schedule_items si WHERE si.schedule_id = sc.id) AS item_count
        FROM schedules sc
        ORDER BY sc.updated_at DESC, sc.name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(ScheduleListItem {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            service_date: row.try_get("service_date")?,
            item_count: row.try_get("item_count")?,
            updated_at: row.try_get("updated_at")?,
        });
    }
    Ok(out)
}

pub async fn get_schedule(pool: &SqlitePool, id: &str) -> AppResult<ScheduleDetail> {
    let mut conn = pool.acquire().await?;

    let sched_row = sqlx::query("SELECT id, name, service_date FROM schedules WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Schedule '{}' not found", id)))?;

    let item_rows = sqlx::query(
        r#"
        SELECT id, item_type, title, reference_id, payload_json, theme_id
        FROM schedule_items
        WHERE schedule_id = ?
        ORDER BY sort_order ASC
        "#,
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;

    let mut items = Vec::with_capacity(item_rows.len());
    for row in item_rows {
        let item_type: String = row.try_get("item_type")?;
        let reference_id: Option<String> = row.try_get("reference_id")?;
        let payload_json: String = row.try_get("payload_json")?;

        let slides = if item_type == "song" {
            if let Some(song_id) = reference_id.as_deref() {
                if let Some(fresh_slides) = load_song_slides_if_exists(&mut conn, song_id).await? {
                    fresh_slides
                } else {
                    serde_json::from_str::<Vec<SlideEntry>>(&payload_json).unwrap_or_default()
                }
            } else {
                serde_json::from_str::<Vec<SlideEntry>>(&payload_json).unwrap_or_default()
            }
        } else {
            serde_json::from_str::<Vec<SlideEntry>>(&payload_json).unwrap_or_default()
        };

        items.push(ScheduleItemSummary {
            id: row.try_get("id")?,
            item_type,
            title: row.try_get("title")?,
            reference_id,
            theme_id: row.try_get("theme_id")?,
            slides: reindex_slides(slides),
        });
    }

    Ok(ScheduleDetail {
        id: sched_row.try_get("id")?,
        name: sched_row.try_get("name")?,
        service_date: sched_row.try_get("service_date")?,
        items,
    })
}

pub async fn save_schedule(
    pool: &SqlitePool,
    input: SaveScheduleInput,
) -> AppResult<ScheduleDetail> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("Schedule name cannot be empty".into()));
    }

    let now = Utc::now().to_rfc3339();
    let schedule_id = clean_opt(input.id).unwrap_or_else(|| Uuid::new_v4().to_string());
    let service_date = clean_opt(input.service_date);

    let mut tx = pool.begin().await?;

    let existing_created_at: Option<String> =
        sqlx::query_scalar("SELECT created_at FROM schedules WHERE id = ?")
            .bind(&schedule_id)
            .fetch_optional(&mut *tx)
            .await?;
    let created_at = existing_created_at.unwrap_or_else(|| now.clone());

    sqlx::query(
        r#"
        INSERT INTO schedules (id, name, service_date, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            service_date = excluded.service_date,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(&schedule_id)
    .bind(&name)
    .bind(&service_date)
    .bind(&created_at)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM schedule_items WHERE schedule_id = ?")
        .bind(&schedule_id)
        .execute(&mut *tx)
        .await?;

    let mut saved_items = Vec::with_capacity(input.items.len());
    for (idx, item) in input.items.into_iter().enumerate() {
        let item_type = validate_item_type(&item.item_type)?;
        let title = item.title.trim().to_string();
        if title.is_empty() {
            return Err(AppError::Validation(
                "Schedule item title cannot be empty".into(),
            ));
        }

        let item_id = clean_opt(item.id).unwrap_or_else(|| Uuid::new_v4().to_string());
        let reference_id = clean_opt(item.reference_id);
        let theme_id = clean_opt(item.theme_id);

        let resolved_slides = if item_type == "song" && item.slides.is_empty() {
            if let Some(song_id) = reference_id.as_deref() {
                load_song_slides_if_exists(&mut tx, song_id)
                    .await?
                    .unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            item.slides
        };

        let reindexed = reindex_slides(resolved_slides);
        let payload_json = serde_json::to_string(&reindexed)?;

        sqlx::query(
            r#"
            INSERT INTO schedule_items (
                id, schedule_id, item_type, title, reference_id, payload_json, theme_id, sort_order
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&item_id)
        .bind(&schedule_id)
        .bind(&item_type)
        .bind(&title)
        .bind(&reference_id)
        .bind(&payload_json)
        .bind(&theme_id)
        .bind(idx as i64)
        .execute(&mut *tx)
        .await?;

        saved_items.push(ScheduleItemSummary {
            id: item_id,
            item_type,
            title,
            reference_id,
            theme_id,
            slides: reindexed,
        });
    }

    tx.commit().await?;

    Ok(ScheduleDetail {
        id: schedule_id,
        name,
        service_date,
        items: saved_items,
    })
}

pub async fn reorder_schedule_items(
    pool: &SqlitePool,
    schedule_id: &str,
    ordered_item_ids: &[String],
) -> AppResult<ScheduleDetail> {
    let mut tx = pool.begin().await?;
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM schedules WHERE id = ?")
        .bind(schedule_id)
        .fetch_optional(&mut *tx)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound(format!(
            "Schedule '{}' not found",
            schedule_id
        )));
    }

    for (idx, item_id) in ordered_item_ids.iter().enumerate() {
        sqlx::query("UPDATE schedule_items SET sort_order = ? WHERE id = ? AND schedule_id = ?")
            .bind(idx as i64)
            .bind(item_id)
            .bind(schedule_id)
            .execute(&mut *tx)
            .await?;
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE schedules SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(schedule_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    get_schedule(pool, schedule_id).await
}

pub async fn delete_schedule(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM schedules WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Schedule '{}' not found", id)));
    }
    Ok(())
}
