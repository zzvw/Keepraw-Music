use std::path::{Path, PathBuf};

const ARTWORK_EXT: &str = "jpg";
/// Hard cap on a single image download. Deezer's `picture_xl` is ~200 KB; we
/// allow 4 MB to leave headroom for upstream changes without exposing the
/// process to runaway responses.
pub const MAX_BYTES: usize = 4 * 1024 * 1024;

/// Resolve the absolute on-disk path for a hash, regardless of whether the
/// file exists yet.
pub fn path_for_hash(dir: &Path, hash: &str) -> PathBuf {
    dir.join(format!("{hash}.{ARTWORK_EXT}"))
}

/// Return the absolute path for a stored hash if (and only if) the file
/// actually exists on disk. Used to suppress stale `picture_path` values when
/// the cache directory has been wiped but the DB still references the hash.
pub fn existing_path(dir: &Path, hash: &str) -> Option<String> {
    let p = path_for_hash(dir, hash);
    if p.exists() {
        Some(p.to_string_lossy().to_string())
    } else {
        None
    }
}

/// The same, for the **profile** artwork dir, where a file keeps the
/// format it was stored in rather than the cache's fixed extension —
/// so the caller has to supply it along with the hash.
///
/// `None` when either half is missing or the file is gone: a row can
/// outlive its file (a wiped artwork dir, a restored backup), and a
/// path that does not resolve is worse than no path, because the caller
/// would paint a broken image instead of its fallback.
pub fn existing_profile_path(
    dir: &Path,
    hash: Option<&str>,
    format: Option<&str>,
) -> Option<String> {
    let (hash, format) = (hash?, format?);
    let path = dir.join(format!("{hash}.{format}"));
    path.exists().then(|| path.to_string_lossy().to_string())
}

/// Resolve an artist/album picture path preferring a local profile-artwork
/// sidecar (`<local_dir>/<local_hash>.<local_format>`, e.g. `artist.jpg`
/// imported into the profile) over the shared Deezer metadata cache
/// ([`existing_path`]). Each candidate is returned only when the file
/// actually exists on disk, so a stale DB reference to a wiped file falls
/// through to the next source instead of yielding a broken path (#350).
///
/// The local sidecar carries its own `format` column (jpg/png/webp) so we
/// take it explicitly; the metadata cache is always `.jpg`, so `cache_hash`
/// goes through [`existing_path`] which knows the extension.
pub fn resolve_local_or_cached_path(
    local_dir: &Path,
    local_hash: Option<&str>,
    local_format: Option<&str>,
    cache_dir: &Path,
    cache_hash: Option<&str>,
) -> Option<String> {
    if let (Some(hash), Some(format)) = (local_hash, local_format) {
        let p = local_dir.join(format!("{hash}.{format}"));
        if p.exists() {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    cache_hash.and_then(|h| existing_path(cache_dir, h))
}
