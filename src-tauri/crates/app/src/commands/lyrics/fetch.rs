//! Local lyrics lookup and import.

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

use super::*;

#[tauri::command]
pub async fn get_lyrics(
    state: tauri::State<'_, AppState>,
    track_id: i64,
) -> AppResult<Option<LyricsPayload>> {
    let pool = state.require_profile_pool().await?;
    read_cached_or_new_sidecar(&pool, track_id).await
}

#[tauri::command]
pub async fn fetch_lyrics(
    state: tauri::State<'_, AppState>,
    track_id: i64,
) -> AppResult<Option<LyricsPayload>> {
    let pool = state.require_profile_pool().await?;
    lookup_local_lyrics(&pool, track_id).await
}

pub(super) async fn lookup_local_lyrics(
    pool: &sqlx::SqlitePool,
    track_id: i64,
) -> AppResult<Option<LyricsPayload>> {
    let cached = read_cached_or_new_sidecar(pool, track_id).await?;
    if cached
        .as_ref()
        .is_some_and(|lyrics| !lyrics.content.trim().is_empty())
    {
        return Ok(cached);
    }
    let Some(meta) = read_track_meta(pool, track_id).await? else {
        return Ok(None);
    };
    try_local_lyrics(pool, track_id, &meta).await
}

#[tauri::command]
pub async fn refetch_lyrics(
    state: tauri::State<'_, AppState>,
    track_id: i64,
) -> AppResult<Option<LyricsPayload>> {
    let pool = state.require_profile_pool().await?;
    let Some(meta) = read_track_meta(&pool, track_id).await? else {
        return Ok(None);
    };
    if let Some(local) = try_local_lyrics(&pool, track_id, &meta).await? {
        return Ok(Some(local));
    }
    read_cached_or_new_sidecar(&pool, track_id).await
}

/// Read a `.lrc` (or any text) file from disk and store it as the
/// track's lyrics, replacing whatever was cached. Format is detected
/// heuristically (`[mm:ss…]` → LRC, else plain).
#[tauri::command]
pub async fn import_lrc_file(
    state: tauri::State<'_, AppState>,
    track_id: i64,
    file_path: String,
) -> AppResult<LyricsPayload> {
    let pool = state.require_profile_pool().await?;
    let file_hash: String = sqlx::query_scalar("SELECT file_hash FROM track WHERE id = ?")
        .bind(track_id)
        .fetch_optional(&*pool)
        .await?
        .ok_or_else(|| AppError::Other(format!("track {track_id} not found")))?;

    let path = file_path.clone();
    // Decoded whatever its encoding, like a sidecar (#910).
    let content = tokio::task::spawn_blocking(move || {
        std::fs::read(&path).map(|raw| keepraw_music_core::text_encoding::decode(&raw).into_owned())
    })
    .await
    .map_err(|e| AppError::Other(format!("lyrics file read panicked: {e}")))?
    .map_err(|e| AppError::Other(format!("read {file_path}: {e}")))?;
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(AppError::Other("imported lyrics file is empty".into()));
    }
    let format = detect_format(trimmed);
    let source = LyricsSource::LrcFile;
    upsert_lyrics(&pool, &file_hash, trimmed, &format, &source, None).await?;
    Ok(LyricsPayload {
        track_id,
        content: trimmed.to_string(),
        format,
        source,
        provider: None,
        source_url: None,
        tag_write_skipped: None,
        associated: Vec::new(),
    })
}
