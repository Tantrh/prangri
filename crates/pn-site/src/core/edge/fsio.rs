//! Bounded, symlink-safe atomic writes delegating to `crate::fsio`.

use crate::core::error::SiteError;
use std::path::Path;

pub(crate) fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    crate::fsio::write_atomic_nofollow(path, bytes)
}
