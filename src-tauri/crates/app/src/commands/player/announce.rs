//! Announcing a new track: the frontend event, the
//! OS now-playing card.

use tauri::{AppHandle, Emitter, Manager};

use crate::{paths::AppPaths, queue::QueueTrack, state::AppState};

use super::*;

/// Emit `player:track-changed` with the full track payload so the
/// frontend can update the PlayerBar metadata (title, artist, album,
/// cover, duration) at the same moment the decoder starts decoding
/// the new track. Used by every command that kicks off a
/// `LoadAndPlay` plus the analytics task's auto-advance path.
///
/// Also refreshes the system-tray tooltip so right-clicking the tray
/// icon shows what's currently playing without opening the window.
pub(crate) fn emit_track_changed(
    app: &AppHandle,
    paths: &AppPaths,
    track: &QueueTrack,
    profile_id: Option<i64>,
) {
    crate::audio::next_track::prewarm_soon(app);
    // A library track is now current, so any remote play queue the user
    // was on is over. This is the single choke point every local-start
    // path funnels through (play_tracks / next / previous / jump /
    // auto-advance / the non-frontend surfaces), which is why the clear
    // lives here rather than being repeated at each one. Remote playback
    // never reaches this function — it drives the engine by URL and never
    // builds a `QueueTrack` — so it never clears itself out from under.
    if let Some(state) = app.try_state::<AppState>() {
        state.remote_playback.clear();
        state.external_playback.clear();
        state.podcast_playback.clear();
    }
    let payload = queue_track_to_payload_with_paths(paths, track.clone(), profile_id);
    let tooltip = match payload.artist_name.as_deref() {
        Some(artist) if !artist.is_empty() => format!("{} — {}", payload.title, artist),
        _ => payload.title.clone(),
    };
    let _ = app.emit("player:track-changed", payload.clone());
    if let Some(tray) = app.tray_by_id("waveflow") {
        let _ = tray.set_tooltip(Some(tooltip));
    }

    // Push the new track to the OS media overlay (SMTC / MPRIS /
    // MediaRemote). Optional — `init` returns None on platforms
    // where souvlaki failed to start.
    if let Some(controls) = app.try_state::<crate::media_controls::MediaControlsHandle>() {
        controls.update_metadata(
            payload.title,
            payload.artist_name,
            payload.album_title,
            payload.artwork_path,
            payload.duration_ms,
        );
        // Reset the OS progress bar to zero so the overlay's
        // scrubber matches the freshly loaded track. The decoder
        // will follow up with the Loading → Playing transition,
        // which keeps the OS state in sync after the actual
        // first samples reach the device.
        controls.update_playback(crate::audio::PlayerState::Playing, 0);
    }

    // Optional native OS toast (off by default). Same fire-and-
    // forget pattern — gated on
    // `app_setting['notifications.track_change']`, no-op when off
    // or when the plugin failed to initialise.
    crate::notifications::schedule(app, track.title.clone(), track.artist_name.clone());
}
