use super::MAX_IMAGE_BYTES;
use tauri::{AppHandle, Emitter};

use keepraw_music_core::artwork::image_format::detect_image_format;
// Shared with the scanner: takes a connection so the caller controls
// the transaction (see CLAUDE.md, "Single writer to SQLite"). This
// module used to carry a pool-taking copy of it, which is what kept
// these paths non-transactional.
use keepraw_music_core::scanner::{upsert_artwork, ArtworkSource};

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

/// Use a local image file as the artist backdrop. Same magic-byte
/// validation as the photo picker (jpg / png / webp).
#[tauri::command]
pub async fn set_artist_background_from_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    artist_id: i64,
    file_path: String,
) -> AppResult<()> {
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    let profile_artwork_dir = state.paths.profile_artwork_dir(profile_id);
    std::fs::create_dir_all(&profile_artwork_dir)?;

    // Checked before the read, not after: a hero is painted full-bleed
    // so it is the one image with a reason to be large, but the file is
    // named by the user.
    let size = std::fs::metadata(&file_path)?.len();
    if size > MAX_IMAGE_BYTES as u64 {
        return Err(AppError::shown(
            crate::error::ShownKind::FileTooLarge,
            format!("image too large ({size} bytes, max {MAX_IMAGE_BYTES})"),
        )
        .with_param(
            "max",
            crate::commands::media_file::human_bytes(MAX_IMAGE_BYTES as u64),
        ));
    }
    let bytes = std::fs::read(&file_path)?;
    let format = detect_image_format(&bytes).ok_or_else(|| {
        AppError::shown(
            crate::error::ShownKind::UnsupportedImage,
            "unsupported image format (expected jpg/png/webp)",
        )
    })?;
    let hash = blake3::hash(&bytes).to_hex().to_string();
    let target = profile_artwork_dir.join(format!("{hash}.{format}"));
    keepraw_music_core::atomic_write::store_content_addressed(&target, &bytes)?;

    set_artist_background_artwork(&pool, artist_id, &hash, format, ArtworkSource::Manual).await?;
    let _ = app.emit("artist:updated", artist_id);
    Ok(())
}

/// Drop the chosen backdrop so the hero falls back to the automatic
/// one: TheAudioDB's first fanart, or the blurred square photo.
#[tauri::command]
pub async fn clear_artist_background(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    artist_id: i64,
) -> AppResult<()> {
    let pool = state.require_profile_pool().await?;
    let res = sqlx::query("UPDATE artist SET background_artwork_id = NULL WHERE id = ?")
        .bind(artist_id)
        .execute(&*pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Other(format!("artist {artist_id} not found")));
    }
    let _ = app.emit("artist:updated", artist_id);
    Ok(())
}

/// Shared tail of the two backdrop setters: register the artwork row and
/// point the artist at it, in one transaction so a missing artist rolls
/// the artwork insert back rather than orphaning it — the discipline the
/// photo setters above follow.
async fn set_artist_background_artwork(
    pool: &sqlx::SqlitePool,
    artist_id: i64,
    hash: &str,
    format: &str,
    source: ArtworkSource,
) -> AppResult<()> {
    // It reads before it writes: a deferred transaction would fail at its
    // first write while another writer (a scan) holds the lock
    // (`db::lock_waiters::begin_write`).
    let mut tx = crate::db::lock_waiters::begin_write(pool).await?;
    let artwork_id = upsert_artwork(&mut tx, hash, format, source).await?;
    let res = sqlx::query("UPDATE artist SET background_artwork_id = ? WHERE id = ?")
        .bind(artwork_id)
        .bind(artist_id)
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Other(format!("artist {artist_id} not found")));
    }
    tx.commit().await?;
    Ok(())
}
