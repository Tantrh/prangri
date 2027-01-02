//! Symlink-safe proof file writes delegating to `crate::fsio`.

use crate::core::error::SiteError;
use std::path::Path;

pub(crate) fn ensure_real_dir(dir: &Path) -> Result<(), SiteError> {
    crate::fsio::ensure_safe_dir_nofollow(dir)
}

pub(crate) fn write_regular_atomic(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    crate::fsio::write_atomic_nofollow(path, bytes)
}
