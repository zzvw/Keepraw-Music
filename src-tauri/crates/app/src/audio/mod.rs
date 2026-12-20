//! Audio playback subsystem.
//!
//! Three-thread architecture:
//! - Tauri command handlers (tokio) send `AudioCmd`s on a crossbeam channel
//! - A dedicated `std::thread` owns the symphonia decoder state
//! - cpal runs a real-time callback that pulls f32 samples from an SPSC ring
//!
//! Shared state lives in `SharedPlayback` — every field is atomic so the
//! audio callback can read/write without locks.
//!
//! This module is built up incrementally across the audio playback
//! checkpoints; `#[allow(dead_code)]` on currently-unwired items keeps
//! cargo quiet until the command layer comes online.

#![allow(dead_code)]

pub mod analytics;
// AutoMix's switch and the hints the analytics task leaves the decoder.
// What a device accepts, asked one device at a time and never during
// enumeration (#593).
pub mod capabilities;
pub mod crossfade;
pub mod decoder;
pub mod default_device;
pub mod dop_pack;
pub mod engine;
pub mod eq;
pub mod events;
// The next track handed to the decoder, sent again when the queue changes.
pub mod next_track;
pub mod output;
// The integer packing of the exclusive backends (WASAPI); tested on
// every system.
#[cfg(any(target_os = "windows", test))]
pub mod pcm_scale;
// Decoding, resampling and ReplayGain live in `keepraw_music_core::playback`;
// `replay_gain` keeps its old path here for the many places that name it.
pub use keepraw_music_core::playback::replay_gain;
pub mod state;
pub mod stereo;
pub mod test_tone;
#[cfg(target_os = "windows")]
pub mod wasapi_exclusive;

pub use engine::{AudioCmd, AudioEngine, OutputMode};
pub use output::list_output_devices;
pub use state::PlayerState;
