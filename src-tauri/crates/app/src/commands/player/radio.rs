use std::sync::atomic::{AtomicI64, Ordering as AtomicOrdering};

use crate::error::AppResult;

static RADIO_TRACK_ID: AtomicI64 = AtomicI64::new(0);

pub(crate) fn next_radio_track_id() -> i64 {
    // `fetch_sub` returns the value *before* the subtraction. We want
    // strictly-negative ids; sub then read.
    RADIO_TRACK_ID.fetch_sub(1, AtomicOrdering::Relaxed) - 1
}

#[tauri::command]
pub async fn get_current_radio_metadata(
) -> AppResult<Option<crate::audio::events::RadioMetadataPayload>> {
    Ok(crate::audio::events::last_radio_metadata())
}
