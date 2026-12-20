use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

/// File name of a profile's picture, in its directory and in its archive.
pub const PROFILE_AVATAR_FILE: &str = "avatar.png";

/// Resolved filesystem paths for the application.
///
/// Layout (on Windows example, equivalent on macOS/Linux via Tauri's data dir):
///
/// ```text
/// <app_data>/waveflow/                 <- `root`
/// ├── app.db                    (global registry + app settings)
/// ├── avatars/                  (created, never written: see `profile_avatar`)
/// └── profiles/
///     └── <profile_id>/
///         ├── data.db           (per-profile database)
///         ├── avatar.png        (the profile's picture, when it has one)
///         ├── motion/           (per-profile manual motion covers, never evicted)
///         ├── canvas/           (per-profile manual Canvas clips, never evicted)
///         └── remote-downloads/ (offline copies the user asked for)
///
/// <cache_root>/                        <- `root` unless the user moved it
/// ├── metadata_artwork/         (shared remote artwork cache, hash-addressed)
/// ├── motion_cache/             (shared animated-cover LRU)
/// ├── canvas_cache/             (shared per-track Canvas LRU)
/// └── profiles/
///     └── <profile_id>/
///         ├── artwork/          (per-profile artwork cache)
///         ├── remote-artwork/   (per-profile remote cover cache)
///         ├── remote-stream/    (per-profile remote audio cache)
///         └── podcast-downloads/ (episodes downloaded, fetched again if lost)
/// ```
///
/// # Why two roots (issue #619)
///
/// Artwork landed on the system drive whatever drive WaveFlow itself was
/// installed on, and a `C:` that is critically low on space takes the
/// whole machine down with it. So the growing, *rebuildable* part of the
/// tree can be pointed somewhere else.
///
/// The split is not "big things move". It is **evictable moves, chosen
/// stays**: every directory under `cache_root` is content-addressed,
/// LRU-evicted or, for podcast episodes, kept under a quota and fetched
/// again from their host, so the worst case of a failed or missing move
/// is a re-fetch. The databases, the manual motion covers, the manual Canvas
/// clips and the offline downloads are things the user would have to
/// recreate by hand, so moving them would be a migration rather than a
/// setting, and they stay put.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    /// Where the rebuildable caches live. Equal to [`Self::root`] unless
    /// the user moved them (issue #619).
    pub cache_root: PathBuf,
    pub app_db: PathBuf,
    /// Created at startup since the first schema and never written: a
    /// profile's picture lives in its own directory
    /// ([`Self::profile_avatar`]). Kept so an install that has it is not
    /// left with a folder nothing accounts for.
    pub avatars_dir: PathBuf,
    pub metadata_artwork_dir: PathBuf,
    /// App-wide, opt-in LRU cache of downloaded animated-album-artwork
    /// (`.mp4`) files — shared across profiles like `metadata_artwork`.
    pub motion_cache_dir: PathBuf,
    /// App-wide, opt-in LRU cache of downloaded per-track Canvas (`.mp4`)
    /// files (issue #473) — same shape as `motion_cache_dir`, separate dir
    /// so the two caches size/evict/clear independently.
    pub canvas_cache_dir: PathBuf,
    pub profiles_dir: PathBuf,
}

impl AppPaths {
    /// Resolve all paths from a Tauri [`AppHandle`].
    ///
    /// Does **not** create any directories on disk. Call [`Self::ensure_dirs`]
    /// after construction to materialize the layout.
    ///
    /// Caches resolve under the same root; [`Self::with_cache_root`]
    /// moves them afterwards, once `app.db` has been opened and the
    /// stored choice read.
    pub fn from_handle(handle: &AppHandle) -> AppResult<Self> {
        let data_dir = handle
            .path()
            .app_data_dir()
            .map_err(|_| AppError::MissingAppDataDir)?;

        Ok(Self::from_root(data_dir.join("waveflow")))
    }

    /// Same layout, resolved from the app-data root alone.
    ///
    /// Creates nothing on disk, same as [`Self::from_handle`].
    pub fn from_root(root: PathBuf) -> Self {
        Self {
            app_db: root.join("app.db"),
            avatars_dir: root.join("avatars"),
            metadata_artwork_dir: root.join("metadata_artwork"),
            motion_cache_dir: root.join("motion_cache"),
            canvas_cache_dir: root.join("canvas_cache"),
            profiles_dir: root.join("profiles"),
            cache_root: root.clone(),
            root,
        }
    }

    /// Same layout with the caches rooted somewhere else (issue #619).
    ///
    /// Only the evictable directories move — see the type-level docs for
    /// why. Passing the default root back in is a no-op, which is what
    /// the "put it back" path in Settings does.
    #[must_use]
    pub fn with_cache_root(mut self, cache_root: PathBuf) -> Self {
        self.metadata_artwork_dir = cache_root.join("metadata_artwork");
        self.motion_cache_dir = cache_root.join("motion_cache");
        self.canvas_cache_dir = cache_root.join("canvas_cache");
        self.cache_root = cache_root;
        self
    }

    /// Every directory that moves with [`Self::cache_root`], paired with
    /// its path relative to that root.
    ///
    /// The app-wide ones only. Per-profile caches are enumerated by
    /// [`Self::profile_cache_dir`], because there is no list of profile
    /// ids at this level.
    ///
    /// Used by the move: copying and verifying walk the same list the
    /// layout is built from, so a directory added to one is impossible
    /// to forget in the other.
    pub fn shared_cache_dirs(&self) -> [(&'static str, &PathBuf); 3] {
        [
            ("metadata_artwork", &self.metadata_artwork_dir),
            ("motion_cache", &self.motion_cache_dir),
            ("canvas_cache", &self.canvas_cache_dir),
        ]
    }

    /// The app-data root for a bundle identifier, without a running app.
    ///
    /// Mirrors what Tauri's own resolver does — `app_data_dir()` is
    /// `dirs::data_dir()/<identifier>` (see `tauri::path::PathResolver`)
    /// — plus the `waveflow/` subdirectory [`Self::from_handle`] appends.
    /// The identifier is read from the generated context at the call
    /// site rather than hardcoded, so `tauri.conf.json` stays the single
    /// source of truth.
    pub fn root_for_identifier(identifier: &str) -> AppResult<PathBuf> {
        dirs::data_dir()
            .ok_or(AppError::MissingAppDataDir)
            .map(|dir| dir.join(identifier).join("waveflow"))
    }

    /// Create every directory that the application expects to exist.
    ///
    pub fn ensure_dirs(&self) -> AppResult<()> {
        std::fs::create_dir_all(&self.root)?;
        std::fs::create_dir_all(&self.cache_root)?;
        std::fs::create_dir_all(&self.avatars_dir)?;
        std::fs::create_dir_all(&self.metadata_artwork_dir)?;
        std::fs::create_dir_all(&self.motion_cache_dir)?;
        std::fs::create_dir_all(&self.canvas_cache_dir)?;
        std::fs::create_dir_all(&self.profiles_dir)?;
        Ok(())
    }

    /// Directory of a given profile (e.g. `<root>/profiles/42`).
    pub fn profile_dir(&self, profile_id: i64) -> PathBuf {
        self.profiles_dir.join(profile_id.to_string())
    }

    /// Per-profile database file (`<profile_dir>/data.db`).
    pub fn profile_db(&self, profile_id: i64) -> PathBuf {
        self.profile_dir(profile_id).join("data.db")
    }

    /// The profile's picture (`<profile_dir>/avatar.png`), a square PNG
    /// made from the file the user picked
    /// ([`waveflow_core::artwork::avatar`]). Under the profile's own
    /// directory rather than the shared `avatars/` one: it is deleted with
    /// the profile, travels in its archive, and the asset protocol already
    /// serves `profiles/**`. One name per profile, so `profile.avatar_hash`
    /// is what tells a new picture from the last one.
    pub fn profile_avatar(&self, profile_id: i64) -> PathBuf {
        self.profile_dir(profile_id).join(PROFILE_AVATAR_FILE)
    }

    /// Directory holding a profile's *caches* (e.g.
    /// `<cache_root>/profiles/42`).
    ///
    /// Identical to [`Self::profile_dir`] until the user moves the
    /// caches; the two diverge from that point on, which is why every
    /// evictable per-profile directory below is built from this one and
    /// every kept one from `profile_dir`.
    pub fn profile_cache_dir(&self, profile_id: i64) -> PathBuf {
        self.cache_root
            .join("profiles")
            .join(profile_id.to_string())
    }

    /// Per-profile artwork cache directory.
    pub fn profile_artwork_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_cache_dir(profile_id).join("artwork")
    }

    /// Per-profile directory for user-supplied animated album covers
    /// (issue #408). Unlike [`Self::motion_cache_dir`] — a 1 GB LRU that
    /// evicts plugin-downloaded mp4s by mtime — a file here was chosen
    /// deliberately by the user and must never be evicted.
    pub fn profile_motion_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_dir(profile_id).join("motion")
    }

    /// Per-profile directory for user-supplied per-track Canvas clips
    /// (issue #442). Like [`Self::profile_motion_dir`] and unlike
    /// [`Self::motion_cache_dir`], a file here was chosen deliberately by the
    /// user and is never evicted; kept separate from `motion/` so a track's
    /// 15 s Canvas and an album's motion cover don't share a namespace.
    pub fn profile_canvas_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_dir(profile_id).join("canvas")
    }

    /// Per-profile cache for the remote server's cover art (RFC-005).
    /// Unlike [`Self::profile_motion_dir`] and [`Self::profile_canvas_dir`],
    /// nothing here was chosen by the user: every file is a download that is
    /// content-addressed and reproducible, so this one *is* evictable — on
    /// the same terms as [`Self::motion_cache_dir`].
    pub fn profile_remote_artwork_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_cache_dir(profile_id).join("remote-artwork")
    }

    /// Downloaded copies of the bound server's tracks — the managed folder.
    ///
    /// Deliberately not a scanned library folder: a download is an offline
    /// copy of a *remote* track, not a new local one, and letting the scanner
    /// index it would create a second entry for a song the library already
    /// knows through the server.
    ///
    /// Separate from the stream cache next door because the two have opposite
    /// lifetimes: the cache is evicted under a budget without asking, and a
    /// download disappears only when its owner says so.
    /// Only the remote source uses this, so it does not exist without it.
    #[cfg(feature = "sync_v2")]
    pub fn profile_remote_download_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_dir(profile_id).join("remote-downloads")
    }

    /// Cached audio for the bound server's tracks. Beside the cover cache
    /// rather than inside it: these are whole songs, and the settings card
    /// reports and clears the two separately because their sizes are orders
    /// of magnitude apart.
    /// Only the remote source uses this, so it does not exist without it.
    #[cfg(feature = "sync_v2")]
    pub fn profile_remote_stream_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_cache_dir(profile_id).join("remote-stream")
    }

    /// Episodes downloaded by this profile (RFC-009): the managed folder.
    ///
    /// Under the cache root and not in a library folder, so neither the scanner
    /// nor the watcher sees it. It moves with the caches because the worst a lost
    /// file costs is fetching the episode again, but nothing evicts it: a download
    /// goes when its owner says so, up to the quota.
    pub fn profile_podcast_download_dir(&self, profile_id: i64) -> PathBuf {
        self.profile_cache_dir(profile_id).join("podcast-downloads")
    }

    /// Create the directory layout required for a brand-new profile.
    pub fn ensure_profile_dirs(&self, profile_id: i64) -> AppResult<()> {
        std::fs::create_dir_all(self.profile_dir(profile_id))?;
        std::fs::create_dir_all(self.profile_cache_dir(profile_id))?;
        std::fs::create_dir_all(self.profile_artwork_dir(profile_id))?;
        std::fs::create_dir_all(self.profile_motion_dir(profile_id))?;
        std::fs::create_dir_all(self.profile_canvas_dir(profile_id))?;
        // Profiles that predate this directory get it on first write instead;
        // the cache creates it on demand rather than trusting this to have run.
        std::fs::create_dir_all(self.profile_remote_artwork_dir(profile_id))?;
        Ok(())
    }

    /// Relative `data_dir` value stored in the `profile` table, so the layout
    /// stays portable if the app data root moves.
    pub fn profile_rel_dir(profile_id: i64) -> String {
        format!("profiles/{}", profile_id)
    }
}
