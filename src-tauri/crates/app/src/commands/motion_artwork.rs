//! Local animated album artwork.

use serde::Serialize;

use tauri::State;
use waveflow_core::artwork::motion_cache;

use super::library_media;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionArtwork {
    pub square_url: String,
    pub tall_url: Option<String>,
}

#[tauri::command]
pub async fn fetch_album_motion_artwork(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    album_id: Option<i64>,
) -> AppResult<Option<MotionArtwork>> {
    match album_id {
        Some(id) => manual_motion_artwork(&app, &state, id).await,
        None => Ok(None),
    }
}

// ----- manual motion cover (issue #408) ------------------------------------

/// Hard cap on a user-supplied motion cover — a deliberately-chosen
/// file deserves a more generous limit than an automated fetch, but
/// still needs *a* ceiling since this directory is never evicted.
const MAX_MANUAL_MP4_BYTES: u64 = 256 * 1024 * 1024;

/// Look up the album's local motion cover.
async fn manual_motion_artwork(
    app: &tauri::AppHandle,
    state: &AppState,
    album_id: i64,
) -> AppResult<Option<MotionArtwork>> {
    // One snapshot: the motion directory is per profile, so a pool paired
    // with an id read after a `switch_profile` would point at the other
    // profile's files.
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT hash, format FROM album_motion_artwork WHERE album_id = ?")
            .bind(album_id)
            .fetch_optional(&*pool)
            .await?;
    let Some((hash, format)) = row else {
        return Ok(None);
    };

    // Both locations are hash-addressed, so the disk says where the cover
    // is (#695). Every folder the album's tracks came from is a candidate,
    // because which one comes first can change when the library is
    // rescanned.
    let profile_dir = state.paths.profile_motion_dir(profile_id);
    let mut candidates =
        library_media::album_media_dirs(&pool, album_id, library_media::MediaKind::Motion).await;
    candidates.push(profile_dir.clone());

    let Some(path) = library_media::find_media_file(candidates, hash, format.clone()).await else {
        // The row outlived its file; the album falls back to its static
        // cover, as it would for one that never had a motion cover.
        tracing::debug!(album_id, "manual motion cover file missing; ignoring it");
        return Ok(None);
    };
    if let Some(parent) = path.parent() {
        if parent != profile_dir {
            library_media::allow_asset_scope(app, parent);
        }
    }
    Ok(Some(MotionArtwork {
        square_url: path.to_string_lossy().into_owned(),
        tall_url: None,
    }))
}

/// Set `album_id`'s manual motion cover from a local mp4 file, replacing
/// any previous one. Validated by magic bytes (rejecting at pick time
/// beats rendering a black rectangle) and size-capped, then hash-addressed
/// into the never-evicted [`AppPaths::profile_motion_dir`] — deliberately
/// NOT [`AppPaths::motion_cache_dir`], which is a 1 GB LRU that would
/// eventually evict a user's own choice (see that field's doc comment).
///
#[tauri::command]
pub async fn set_album_motion_artwork_from_file(
    state: State<'_, AppState>,
    album_id: i64,
    file_path: String,
) -> AppResult<()> {
    // One snapshot: two separate reads can straddle a `switch_profile`,
    // and this pair decides both which library the album belongs to and
    // which profile directory the fallback writes into -- a mismatch
    // would file the cover under the other profile.
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    // Next to the music when the user asked for that and the folder
    // accepts it, in the app's own directory otherwise (#695).
    let profile_motion_dir = state.paths.profile_motion_dir(profile_id);
    let motion_dir = library_media::album_write_dir_for(
        &state,
        &pool,
        profile_motion_dir.clone(),
        album_id,
        library_media::MediaKind::Motion,
    )
    .await;

    let hash = library_media::store_mp4_with_fallback(
        &motion_dir,
        &profile_motion_dir,
        &file_path,
        MAX_MANUAL_MP4_BYTES,
    )
    .await?;

    sqlx::query(
        "INSERT INTO album_motion_artwork (album_id, hash, format, created_at)
         VALUES (?, ?, 'mp4', ?)
         ON CONFLICT(album_id) DO UPDATE SET
            hash = excluded.hash, format = excluded.format, created_at = excluded.created_at",
    )
    .bind(album_id)
    .bind(&hash)
    .bind(chrono::Utc::now().timestamp_millis())
    .execute(&*pool)
    .await?;

    Ok(())
}

/// Whether `album_id` has a manual motion cover set — the row, not the
/// file, which is what "Remove" acts on. Asked by the picker directly
/// rather than through the motion-cover lookup, which answers nothing when
/// motion covers are turned off or the album has no artist (#766).
#[tauri::command]
pub async fn has_manual_album_motion_artwork(
    state: State<'_, AppState>,
    album_id: i64,
) -> AppResult<bool> {
    let pool = state.require_profile_pool().await?;
    Ok(
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM album_motion_artwork WHERE album_id = ?)")
            .bind(album_id)
            .fetch_one(&*pool)
            .await?,
    )
}

/// Remove the album's local motion cover.
#[tauri::command]
pub async fn clear_album_motion_artwork(
    state: State<'_, AppState>,
    album_id: i64,
) -> AppResult<()> {
    let pool = state.require_profile_pool().await?;
    sqlx::query("DELETE FROM album_motion_artwork WHERE album_id = ?")
        .bind(album_id)
        .execute(&*pool)
        .await?;
    Ok(())
}

/// Delete every cached motion mp4 (and any leftover `.part` temporaries),
/// the Linux playback copies included.
#[tauri::command]
pub async fn clear_motion_cache(state: State<'_, AppState>) -> AppResult<()> {
    let dir = state.paths.motion_cache_dir.clone();
    tokio::task::spawn_blocking(move || {
        motion_cache::clear(&dir);
        motion_cache::clear(&dir.join("linux-playback"));
    })
    .await
    .map_err(|e| AppError::Other(format!("spawn_blocking: {e}")))?;
    Ok(())
}
