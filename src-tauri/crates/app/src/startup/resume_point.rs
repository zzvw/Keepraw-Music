//! The resume point the next launch offers back (#624).

use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Listener, Manager};

use crate::audio::{AudioEngine, PlayerState};
use crate::queue;
use crate::state::AppState;

/// The track and position a resume point would name right now, or `None`
/// when there is nothing to come back to.
///
/// Radio and the remote queue use negative sentinels and nothing loaded is
/// `0`; neither has a `track` row for [`queue::restore_state`] to find. A
/// track that ran to its end is named at `0` — see
/// [`crate::audio::state::SharedPlayback::resume_point`].
fn current_resume_point(app: &AppHandle) -> Option<(i64, u64)> {
    let engine = app.try_state::<Arc<AudioEngine>>()?;
    engine.shared().resume_point()
}

/// Persist where playback is, so the next launch can offer it back.
/// Returns whether the point reached the database.
///
/// Idempotent, so every caller can write without coordinating with the
/// others: the exit event and the periodic saver.
pub(crate) async fn write_resume_point(app: &AppHandle) -> bool {
    let Some((track_id, position_ms)) = current_resume_point(app) else {
        return false;
    };
    let state = app.state::<AppState>();
    // Pin the write to the profile that is playing, captured before the
    // await and without waiting for the lock: one we cannot take means a
    // switch is under way, and the profile being switched to must not
    // receive this track's resume point (#485).
    let profile_id = state
        .profile
        .try_read()
        .ok()
        .and_then(|active| active.as_ref().map(|p| p.profile_id));
    let Some(profile_id) = profile_id else {
        return false;
    };
    let Ok(pool) = state.require_profile_pool_for(Some(profile_id)).await else {
        return false;
    };
    if let Err(err) = queue::persist_resume_point(&pool, track_id, position_ms).await {
        tracing::warn!(%err, "resume point not persisted");
        return false;
    }
    true
}

pub(super) fn start_periodic_saves(app: &AppHandle) {
    #[derive(serde::Deserialize)]
    struct StateEvent {
        state: String,
    }

    let (playing, mut changes) = tokio::sync::watch::channel(false);
    app.listen("player:state", move |event| {
        if let Ok(event) = serde_json::from_str::<StateEvent>(event.payload()) {
            playing.send_if_modified(|current| {
                let next = event.state == PlayerState::Playing.as_str();
                let changed = *current != next;
                *current = next;
                changed
            });
        }
    });
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut last = None;
        loop {
            let playing = *changes.borrow_and_update();
            if !playing {
                if changes.changed().await.is_err() {
                    return;
                }
                continue;
            }
            tokio::select! {
                biased;
                change = changes.changed() => {
                    if change.is_err() {
                        return;
                    }
                }
                _ = tokio::time::sleep(Duration::from_secs(10)) => {
                    let Some((track, position)) = current_resume_point(&app) else {
                        continue;
                    };
                    let coarse = (track, position / 1000);
                    if last != Some(coarse) && write_resume_point(&app).await {
                        last = Some(coarse);
                    }
                }
            }
        }
    });
}
