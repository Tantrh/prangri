//! Bounded, symlink-safe theme asset file access delegating to `crate::fsio`.

use super::*;

pub(super) fn reject_symlink_dir(dir: &Path) -> Result<(), SiteError> {
    crate::fsio::reject_symlink_dir(dir)
}

pub(super) fn ensure_real_dir(dir: &Path) -> Result<(), SiteError> {
    crate::fsio::ensure_safe_dir_nofollow(dir)
}

pub(super) fn is_real_dir(dir: &Path) -> Result<bool, SiteError> {
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        crate::fsio::reject_symlink_ancestors(parent)?;
    }
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if crate::is_symlink_or_reparse(&meta) {
                return Err(SiteError::SecurityViolation(format!(
                    "directory '{}' must not be a symlink",
                    dir.display()
                )));
            }
            Ok(meta.file_type().is_dir())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(SiteError::Io(e)),
    }
}

pub(super) fn read_regular_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    crate::fsio::read_regular_bytes_capped(path, max_bytes, "asset")
}

pub(super) fn write_regular_atomic(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    crate::fsio::write_atomic_nofollow(path, bytes)
}

pub(super) fn copy_regular_asset(src: &Path, dst: &Path) -> Result<(), SiteError> {
    let bytes = read_regular_capped(src, MAX_BRAND_ASSET_BYTES)?;
    write_regular_atomic(dst, &bytes)
}

pub(super) fn read_dir_bounded(dir: &Path) -> Result<Vec<fs::DirEntry>, SiteError> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if entries.len() >= MAX_THEME_DIR_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "directory '{}' exceeded {MAX_THEME_DIR_ENTRIES} entries",
                dir.display()
            )));
        }
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    Ok(entries)
}
