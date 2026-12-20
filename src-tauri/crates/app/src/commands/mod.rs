//! Tauri commands exposed to the frontend.
//!
//! Commands are grouped by domain. Each submodule declares the types shared
//! with the frontend via `serde`, plus the `#[tauri::command]` entry points.

pub mod app_info;
pub mod artist_overrides;
pub mod artist_split;
pub mod browse;
pub mod changelog;
pub mod clip;
pub mod deezer;
pub mod desktop_lyrics;
pub mod diagnostics;
pub mod disk_usage;
pub mod display_backend;
pub mod duplicates;
pub mod edit;
pub mod global_shortcuts;
pub mod integration;
pub mod inventory;
pub mod library;
pub mod lyrics;
pub mod maintenance;
pub mod media_file;
pub mod player;
pub mod playlist;
pub mod playlist_cover;
pub mod playlist_import;
pub mod preferences;
pub mod profile;
pub mod profile_avatar;
pub mod profile_io;
pub mod radio;
pub(crate) mod rating_order;
pub mod ready;
pub mod renderer;
pub mod replace;
pub mod scan;
pub mod share_image;
pub mod sidebar_pins;
pub mod sleep_timer;
pub mod smart_playlists;
pub mod storage;
pub mod tag_workshop;
pub mod tasks;
pub mod track;
pub mod track_tags;
pub mod tray;
pub mod years;
