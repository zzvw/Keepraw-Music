//! Thin re-export — the real thumbnail pipeline moved to
//! [`keepraw_music_core::artwork::thumbnails`] in step 6.a of the Phase 1.a
//! refactor. Kept here so existing `crate::thumbnails::*` call sites
//! resolve without churn.

pub use keepraw_music_core::artwork::thumbnails::*;
