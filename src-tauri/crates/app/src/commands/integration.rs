use crate::{error::AppResult, state::AppState};

#[tauri::command]
pub async fn get_notifications_track_change(state: tauri::State<'_, AppState>) -> AppResult<bool> {
    Ok(crate::notifications::read_enabled(&state.app_db).await)
}

/// Toggle native track-change notifications. Persists to `app_setting`.
/// Takes effect on the **next** track change — we don't fire a toast
/// for the current track because that would be noise immediately after
/// the user flipped the toggle.
#[tauri::command]
pub async fn set_notifications_track_change(
    state: tauri::State<'_, AppState>,
    enabled: bool,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'bool', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(crate::notifications::TRACK_CHANGE_KEY)
    .bind(if enabled { "true" } else { "false" })
    .bind(chrono::Utc::now().timestamp_millis())
    .execute(&state.app_db)
    .await?;
    Ok(())
}
