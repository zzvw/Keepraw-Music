//! Default destination for edited lyrics.

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

use super::*;

pub const LYRICS_DEFAULT_DESTINATION_KEY: &str = "lyrics.default_destination";

/// Read the app-wide destination through a **profile** pool, which has
/// `app.db` attached as `app` — so the fetch paths, which hold a profile
/// pool and no `AppState`, can ask without threading one through.
///
/// Missing or unparseable row falls back to `Tag`, like the command below.
pub(super) async fn read_default_destination(
    pool: &sqlx::SqlitePool,
) -> AppResult<LyricsDestination> {
    let row: Option<String> = sqlx::query_scalar("SELECT value FROM app.app_setting WHERE key = ?")
        .bind(LYRICS_DEFAULT_DESTINATION_KEY)
        .fetch_optional(pool)
        .await?;
    Ok(row
        .as_deref()
        .and_then(LyricsDestination::parse)
        .unwrap_or(LyricsDestination::Tag))
}

/// Read the app-wide default. Missing row falls back to `Tag` so
/// existing installs keep the pre-#201 behaviour until the user opts
/// into the new flow (either from the onboarding step or the
/// Settings → Lyrics card).
#[tauri::command]
pub async fn get_lyrics_default_destination(
    state: tauri::State<'_, AppState>,
) -> AppResult<String> {
    let row: Option<String> = sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
        .bind(LYRICS_DEFAULT_DESTINATION_KEY)
        .fetch_optional(&state.app_db)
        .await?;
    let resolved = row
        .as_deref()
        .and_then(LyricsDestination::parse)
        .unwrap_or(LyricsDestination::Tag);
    Ok(resolved.as_str().to_string())
}

/// Persist the user's pick. Rejects unknown values with an explicit
/// error so a typo from the frontend doesn't silently land an
/// unparseable row that the next read would discard back to default.
#[tauri::command]
pub async fn set_lyrics_default_destination(
    state: tauri::State<'_, AppState>,
    destination: String,
) -> AppResult<String> {
    let parsed = LyricsDestination::parse(&destination).ok_or_else(|| {
        AppError::Other(format!(
            "set_lyrics_default_destination: unsupported value '{destination}' (expected tag, sidecar, db_only)"
        ))
    })?;
    let value = parsed.as_str();
    let now = chrono::Utc::now().timestamp_millis();
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'string', ?)
         ON CONFLICT(key) DO UPDATE SET
            value = excluded.value,
            value_type = excluded.value_type,
            updated_at = excluded.updated_at",
    )
    .bind(LYRICS_DEFAULT_DESTINATION_KEY)
    .bind(value)
    .bind(now)
    .execute(&state.app_db)
    .await?;
    Ok(value.to_string())
}
