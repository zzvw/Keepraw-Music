//! # keepraw-music-core
//!
//! Business logic shared between the Keepraw Music desktop app (`crates/app`,
//! Tauri 2) and the future `keepraw-music-server` (axum, RFC-001 §6.2).
//!
//! See [`docs/architecture/crates.md`](../../../../docs/architecture/crates.md)
//! for the split rules. In short: anything that could run inside an axum
//! handler (parsing, metadata enrichment, DSD conversion, repository
//! traits, smart-playlist algorithms) belongs here; anything coupled to
//! the Tauri runtime or to the real-time `cpal` audio engine stays in
//! `crates/app`.

pub mod album_completeness;
pub mod album_playback;
pub mod artwork;
pub mod atomic_write;
pub mod audio_format;
pub mod domain;
pub mod enrichment;
pub mod error;
pub mod handoff;
pub mod inventory;
pub mod lyrics;
pub mod markup;
pub mod metadata;
pub mod mood;
pub mod network_locator;
// Decoding for playback; the server, which plays nothing, leaves it off.
#[cfg(feature = "playback")]
#[cfg_attr(docsrs, doc(cfg(feature = "playback")))]
pub mod playback;
pub mod playlist_import;
pub mod repository;
pub mod scanner;
pub mod search;
#[cfg(feature = "sqlite")]
pub mod similar;
pub mod smart_playlists;
pub mod sync;
pub mod tag_workshop;
pub mod tagio;
pub mod text_encoding;
pub mod xml_guard;
