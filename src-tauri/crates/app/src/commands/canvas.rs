//! Per-track looping Canvas (issue #442) — a short muted mp4 the user sets
//! on a single track, played behind the now-playing view Spotify-Canvas
//! style. Mirrors the manual motion-cover path (issue #408,
//! [`super::motion_artwork`]) but keyed per TRACK instead of per album, and
//! stored in its own [`AppPaths::profile_canvas_dir`] namespace.
//!
//! Core-only in spirit: nothing here touches a plugin or the network. The
//! file is picked by the user, validated by magic bytes, hash-addressed into
//! a never-evicted directory, and surfaced back to the webview as a local
//! path the `<video>` overlay converts through the asset protocol.

use serde::Serialize;

use tauri::{AppHandle, State};
use waveflow_core::artwork::motion_cache;

use super::library_media;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Hard cap on a user-supplied Canvas clip, mirroring
/// [`super::motion_artwork`]'s manual-cover cap: a deliberately-chosen file
/// deserves a generous ceiling, but still needs *a* limit since this
/// directory is never evicted. Raised with that one — a 4K clip a user
/// picks by hand did not fit under the old 64 MiB.
const MAX_CANVAS_MP4_BYTES: u64 = 256 * 1024 * 1024;

/// A track's Canvas clip, resolved to a local absolute path the webview
/// renders through `convertFileSrc`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackCanvas {
    /// Absolute path to the on-disk mp4 — in the profile's `canvas/` dir,
    /// or in the track's own library folder when the clip was kept there
    /// (issue #695).
    pub local_path: String,
}

/// Look up `track_id`'s Canvas clip, if one was set via
/// [`set_track_canvas_from_file`]. Returns `None` when the track has none —
/// callers render the static cover in that case.
#[tauri::command]
pub async fn get_track_canvas(
    app: AppHandle,
    state: State<'_, AppState>,
    track_id: i64,
) -> AppResult<Option<TrackCanvas>> {
    // One snapshot: the artwork and canvas directories are per profile, so
    // pairing a pool with an id read after a `switch_profile` would point
    // at the other profile's files.
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT hash, format FROM track_canvas WHERE track_id = ?")
            .bind(track_id)
            .fetch_optional(&*pool)
            .await?;
    let Some((hash, format)) = row else {
        return Ok(None);
    };

    // Both locations are hash-addressed, so the disk answers where the
    // clip is and no column has to be kept in step with it (#695). The
    // library comes first: a clip the user moved there wins over a
    // leftover copy in the profile directory.
    let profile_dir = state.paths.profile_canvas_dir(profile_id);
    let mut candidates = Vec::with_capacity(2);
    if let Some(dir) =
        library_media::track_media_dir(&pool, track_id, library_media::MediaKind::Canvas).await
    {
        candidates.push(dir);
    }
    candidates.push(profile_dir.clone());

    let Some(path) = library_media::find_media_file(candidates, hash, format.clone()).await else {
        // The row outlived its file -- a library folder that went away, a
        // clip deleted by hand. The now-playing view falls back to the
        // cover, which is what it does for a track that never had one.
        return Ok(None);
    };
    if let Some(parent) = path.parent() {
        if parent != profile_dir {
            // A path outside the app's own directories is not in the
            // static asset scope, so the `<video>` would refuse to load it.
            library_media::allow_asset_scope(&app, parent);
        }
    }
    Ok(Some(TrackCanvas {
        local_path: path.to_string_lossy().into_owned(),
    }))
}

/// Set `track_id`'s Canvas from a local mp4 file, replacing any previous
/// one. Validated by magic bytes (rejecting at pick time beats rendering a
/// black rectangle) and size-capped, then hash-addressed into the
/// never-evicted [`AppPaths::profile_canvas_dir`].
#[tauri::command]
pub async fn set_track_canvas_from_file(
    state: State<'_, AppState>,
    track_id: i64,
    file_path: String,
) -> AppResult<()> {
    let (pool, profile_id) = state.require_profile_snapshot().await?;
    // Next to the music when the user asked for that and the folder
    // accepts it, in the app's own directory otherwise (#695).
    let profile_canvas_dir = state.paths.profile_canvas_dir(profile_id);
    let canvas_dir = library_media::write_dir_for(
        &state,
        &pool,
        profile_canvas_dir.clone(),
        track_id,
        library_media::MediaKind::Canvas,
    )
    .await;

    let hash = library_media::store_mp4_with_fallback(
        &canvas_dir,
        &profile_canvas_dir,
        &file_path,
        MAX_CANVAS_MP4_BYTES,
    )
    .await?;

    sqlx::query(
        "INSERT INTO track_canvas (track_id, hash, format, created_at)
         VALUES (?, ?, 'mp4', ?)
         ON CONFLICT(track_id) DO UPDATE SET
            hash = excluded.hash, format = excluded.format, created_at = excluded.created_at",
    )
    .bind(track_id)
    .bind(&hash)
    .bind(chrono::Utc::now().timestamp_millis())
    .execute(&*pool)
    .await?;

    Ok(())
}

/// Clear `track_id`'s Canvas, if any — the now-playing view falls back to
/// the static cover. The old file is left on disk (same "future GC pass"
/// tradeoff as the manual motion cover); a no-op when there was nothing to
/// clear.
#[tauri::command]
pub async fn clear_track_canvas(state: State<'_, AppState>, track_id: i64) -> AppResult<()> {
    let pool = state.require_profile_pool().await?;
    sqlx::query("DELETE FROM track_canvas WHERE track_id = ?")
        .bind(track_id)
        .execute(&*pool)
        .await?;
    Ok(())
}

/// Delete every cached Canvas mp4 (and any leftover `.part` temporaries).
#[tauri::command]
pub async fn clear_canvas_cache(state: State<'_, AppState>) -> AppResult<()> {
    let dir = state.paths.canvas_cache_dir.clone();
    tokio::task::spawn_blocking(move || motion_cache::clear(&dir))
        .await
        .map_err(|e| AppError::Other(format!("spawn_blocking: {e}")))?;
    Ok(())
}
