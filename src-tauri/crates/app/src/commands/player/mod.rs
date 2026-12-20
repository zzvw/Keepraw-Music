//! Tauri command handlers for the audio player.
//!
//! These are thin wrappers: they validate the arguments, send an
//! [`AudioCmd`] on the engine's command channel, and optionally read
//! lock-free state from [`SharedPlayback`] for the "get state" style
//! queries. They never touch the decoder thread directly.
//!
//! Queue-dependent commands (`player_play_tracks`, `player_next`,
//! `player_previous`) fill the persistent `queue_item` table via the
//! [`crate::queue`] module and then self-send a `LoadAndPlay` to the
//! decoder thread.

use crate::audio::replay_gain::TrackGain;

mod announce;
mod eq;
mod external;
mod output;
mod payload;
mod play;
mod radio;
mod settings;
mod shuffle;
mod snapshot;
mod sound;
mod transport;

pub(crate) use announce::*;
pub use eq::*;
pub use external::*;
pub use output::*;
pub use payload::*;
pub use play::*;
pub use radio::*;
pub(crate) use settings::*;
pub use shuffle::*;
pub use snapshot::*;
pub use sound::*;
pub use transport::*;

pub(crate) async fn fetch_replay_gain(pool: &sqlx::SqlitePool, track_id: i64) -> TrackGain {
    let row = sqlx::query_as::<_, (Option<f64>, Option<f64>, Option<f64>, Option<f64>)>(
        "SELECT rg_track_gain_db, rg_track_peak, rg_album_gain_db, rg_album_peak
           FROM track WHERE id = ?",
    )
    .bind(track_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();

    match row {
        Some((gain_db, peak, album_gain_db, album_peak)) => TrackGain {
            gain_db,
            peak,
            peak_unverified: false,
            album_gain_db,
            album_peak,
        },
        None => TrackGain::default(),
    }
}

#[cfg(test)]
mod album_ordering_tests;

#[cfg(test)]
mod setting_write_tests;
