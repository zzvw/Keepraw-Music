mod artwork;
mod backdrop;

pub use artwork::*;
pub use backdrop::*;

pub(crate) const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
