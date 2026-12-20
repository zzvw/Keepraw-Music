//! Thin re-export — the smart-playlist engine moved to
//! [`keepraw_music_core::smart_playlists`] in step 6.c of the Phase 1.a
//! refactor. Submodules are re-exported individually so existing
//! `crate::smart_playlists::{cover, custom}::*`
//! paths keep resolving without churn.

pub use keepraw_music_core::smart_playlists::{cover, custom, SmartPlaylistRules};
