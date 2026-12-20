//! The directory Keepraw Music keeps its own media in, inside a user's
//! library folder — and the one rule every walker has to know about it.
//!
use std::path::Path;

/// The directory name Keepraw Music reserves inside a library folder.
///
/// The leading dot hides it from file managers, which is courtesy; what
/// actually keeps it out of the library is this constant being honoured
/// by every walker.
pub const RESERVED_DIR_NAME: &str = ".keepraw";

/// Whether a directory entry's own name is the reserved one.
///
/// For a walker that can prune a subtree as it meets it — cheaper than
/// testing full paths, and it skips the whole branch rather than each
/// file in it.
pub fn is_reserved_dir_name(name: &std::ffi::OsStr) -> bool {
    name == RESERVED_DIR_NAME
}

/// Whether `path` lies inside the reserved directory of `root`.
///
/// **Relative to the root on purpose.** Testing every component of an
/// absolute path would exclude a whole library that happens to sit under
/// a directory of that name — someone whose music lives in
/// `~/.keepraw/Music` would have an empty library and no way to tell
/// why.
///
/// A path that is not under `root` answers `false`: the caller then
/// treats it as ordinary, which for the watcher means one scan it did not
/// strictly need — the safe direction.
pub fn is_in_reserved_dir(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .map(|relative| {
            relative
                .components()
                .any(|component| is_reserved_dir_name(component.as_os_str()))
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests;
