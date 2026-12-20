//! Lyrics fetch + cache.
//!
//! Lazy multi-tier lookup, in order:
//!   1. Local DB cache (`lyrics` table, keyed by `track_id`)
//!   2. Embedded lyrics tag inside the audio file (via lofty), preferring
//!      a synced `SYNCEDLYRICS` tag over the plain `USLT` / `LYRICS` ones
//!   3. Local sidecar file — `{stem}.ttml` / `{stem}.lrc` / `{stem}.txt`
//!      next to the audio file, or inside a `Lyrics/` (case-insensitive)
//!      subfolder next to it. The richest wins (synced, then word-timed,
//!      then the newest file, then `.ttml` > `.lrc` > `.txt`).
//!   4. The generic `description` field — last of the local tiers,
//!      because it is the only one that is a guess about a field meant
//!      for something else

mod cache;
mod editor;
mod fetch;
mod file;
mod format;
mod local;
mod model;
mod save;
mod settings;

use cache::*;
pub use editor::*;
pub use fetch::*;
pub use file::*;
use format::*;
use local::*;
pub use model::*;
pub use save::*;
pub use settings::*;

#[cfg(test)]
mod tests;
