use crate::error::{AppError, AppResult};
use crate::media::validate_media_filename;
use crate::state::presentation::{ObsLowerThirdStyle, ProjectorStyle, Theme};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveThemeInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub is_default: bool,
    pub projector_style: ProjectorStyle,
    pub obs_lower_third_style: ObsLowerThirdStyle,
    #[serde(default)]
    pub logo_media_path: Option<String>,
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

fn row_to_theme(row: &sqlx::sqlite::SqliteRow) -> AppResult<Theme> {
    let projector_json: String = row.try_get("projector_style_json")?;
    let obs_json: String = row.try_get("obs_lower_third_style_json")?;
    let is_default_int: i64 = row.try_get("is_default")?;

    Ok(Theme {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        is_default: is_default_int != 0,
        projector_style: serde_json::from_str(&projector_json)?,
        obs_lower_third_style: serde_json::from_str(&obs_json)?,
        logo_media_path: row.try_get("logo_media_path")?,
    })
}

pub async fn list_themes(pool: &SqlitePool) -> AppResult<Vec<Theme>> {
    let rows = sqlx::query(
        r#"
        SELECT id, name, is_default, projector_style_json, obs_lower_third_style_json, logo_media_path
        FROM themes
        ORDER BY is_default DESC, name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    rows.iter().map(row_to_theme).collect()
}

pub async fn get_theme(pool: &SqlitePool, id: &str) -> AppResult<Theme> {
    let row = sqlx::query(
        r#"
        SELECT id, name, is_default, projector_style_json, obs_lower_third_style_json, logo_media_path
        FROM themes
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Theme '{}' not found", id)))?;

    row_to_theme(&row)
}

pub async fn get_default_theme(pool: &SqlitePool) -> AppResult<Theme> {
    let row = sqlx::query(
        r#"
        SELECT id, name, is_default, projector_style_json, obs_lower_third_style_json, logo_media_path
        FROM themes
        ORDER BY is_default DESC, created_at ASC
        LIMIT 1
        "#,
    )
    .fetch_optional(pool)
    .await?;

    match row {
        Some(r) => row_to_theme(&r),
        None => Ok(Theme::default_dark()),
    }
}

pub async fn save_theme(pool: &SqlitePool, mut input: SaveThemeInput) -> AppResult<Theme> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("Theme name cannot be empty".into()));
    }

    input.projector_style.background_media = clean_opt(input.projector_style.background_media);
    if let Some(bg_media) = input.projector_style.background_media.as_deref() {
        validate_media_filename(bg_media).map_err(|_| {
            AppError::Validation(format!(
                "Invalid backgroundMedia filename '{}'. Must be an imported local media filename.",
                bg_media
            ))
        })?;
    }

    let logo_media_path = clean_opt(input.logo_media_path);
    if let Some(logo) = logo_media_path.as_deref() {
        validate_media_filename(logo).map_err(|_| {
            AppError::Validation(format!(
                "Invalid logoMediaPath filename '{}'. Must be an imported local media filename.",
                logo
            ))
        })?;
    }

    let now = Utc::now().to_rfc3339();
    let theme_id = clean_opt(input.id).unwrap_or_else(|| Uuid::new_v4().to_string());
    let proj_json = serde_json::to_string(&input.projector_style)?;
    let obs_json = serde_json::to_string(&input.obs_lower_third_style)?;

    let mut tx = pool.begin().await?;

    let existing_created_at: Option<String> =
        sqlx::query_scalar("SELECT created_at FROM themes WHERE id = ?")
            .bind(&theme_id)
            .fetch_optional(&mut *tx)
            .await?;
    let created_at = existing_created_at.unwrap_or_else(|| now.clone());

    if input.is_default {
        sqlx::query("UPDATE themes SET is_default = 0")
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query(
        r#"
        INSERT INTO themes (
            id, name, is_default, projector_style_json, obs_lower_third_style_json,
            logo_media_path, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            is_default = excluded.is_default,
            projector_style_json = excluded.projector_style_json,
            obs_lower_third_style_json = excluded.obs_lower_third_style_json,
            logo_media_path = excluded.logo_media_path,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(&theme_id)
    .bind(&name)
    .bind(if input.is_default { 1i64 } else { 0i64 })
    .bind(&proj_json)
    .bind(&obs_json)
    .bind(&logo_media_path)
    .bind(&created_at)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Theme {
        id: theme_id,
        name,
        is_default: input.is_default,
        projector_style: input.projector_style,
        obs_lower_third_style: input.obs_lower_third_style,
        logo_media_path,
    })
}

pub async fn delete_theme(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;

    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM themes")
        .fetch_one(&mut *tx)
        .await?;
    if total <= 1 {
        return Err(AppError::Validation(
            "Cannot delete the only remaining theme".into(),
        ));
    }

    let was_default: Option<i64> = sqlx::query_scalar("SELECT is_default FROM themes WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some(was_default) = was_default else {
        return Err(AppError::NotFound(format!("Theme '{}' not found", id)));
    };

    sqlx::query("DELETE FROM themes WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    if was_default != 0 {
        sqlx::query(
            "UPDATE themes SET is_default = 1 WHERE id = (SELECT id FROM themes ORDER BY created_at ASC LIMIT 1)",
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}
