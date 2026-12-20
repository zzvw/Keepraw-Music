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

#[tauri::command]
pub async fn set_album_artwork_from_file(
    state: tauri::State<'_, AppState>,
    album_id: i64,
    file_path: String,
) -> AppResult<()> {
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    let profile_artwork_dir = state.paths.profile_artwork_dir(profile_id);
    std::fs::create_dir_all(&profile_artwork_dir)?;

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
    crate::thumbnails::spawn_thumbnail_job(target, profile_artwork_dir.clone(), hash.clone());

    // One transaction so the artwork row and the album link land
    // together — see `upsert_artwork`'s contract in CLAUDE.md.
    let mut tx = pool.begin().await?;
    let artwork_id = upsert_artwork(&mut tx, &hash, format, ArtworkSource::Manual).await?;
    let res =
        sqlx::query("UPDATE album SET artwork_id = ?, artwork_source = 'manual' WHERE id = ?")
            .bind(artwork_id)
            .bind(album_id)
            .execute(&mut *tx)
            .await?;
    // Matching no row means the album is gone (stale UI, concurrent
    // delete). Returning early leaves `tx` un-committed, so the artwork
    // insert rolls back instead of landing with nothing pointing at it —
    // and the caller hears about it rather than getting a silent success.
    if res.rows_affected() == 0 {
        return Err(AppError::Other(format!("album {album_id} not found")));
    }
    tx.commit().await?;

    Ok(())
}

/// Manually upload an image file as the artist photo. Same magic-byte
/// validation as `set_album_artwork_from_file` (jpg / png / webp).
#[tauri::command]
pub async fn set_artist_artwork_from_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    artist_id: i64,
    file_path: String,
) -> AppResult<()> {
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    let profile_artwork_dir = state.paths.profile_artwork_dir(profile_id);
    std::fs::create_dir_all(&profile_artwork_dir)?;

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
    crate::thumbnails::spawn_thumbnail_job(target, profile_artwork_dir.clone(), hash.clone());

    // Same transaction discipline as the album paths above. The
    // early return below leaves `tx` un-committed, so a missing artist
    // rolls the artwork insert back rather than orphaning it.
    let mut tx = pool.begin().await?;
    let artwork_id = upsert_artwork(&mut tx, &hash, format, ArtworkSource::Manual).await?;
    let res = sqlx::query("UPDATE artist SET artwork_id = ? WHERE id = ?")
        .bind(artwork_id)
        .bind(artist_id)
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Other(format!("artist {artist_id} not found")));
    }
    tx.commit().await?;
    let _ = app.emit("artist:updated", artist_id);

    Ok(())
}

/// Detach the current artist image from the artist. The orphaned `artwork` row (if no
/// longer referenced) is left in place — a future GC pass can sweep it.
#[tauri::command]
pub async fn clear_artist_artwork(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    artist_id: i64,
) -> AppResult<()> {
    let pool = state.require_profile_pool().await?;
    let res = sqlx::query("UPDATE artist SET artwork_id = NULL WHERE id = ?")
        .bind(artist_id)
        .execute(&*pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Other(format!("artist {artist_id} not found")));
    }
    let _ = app.emit("artist:updated", artist_id);
    Ok(())
}
