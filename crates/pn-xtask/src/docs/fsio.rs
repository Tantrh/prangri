//! Bounded, symlink-safe file access for the docs checks.

use super::*;

pub(super) fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_dir())
}

pub(super) fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_file())
}

pub(super) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    crate::fsio::read_regular_utf8_capped(path, max_bytes)
}

pub(super) fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    crate::fsio::write_regular_atomic_nofollow(path, bytes)
}

pub(super) fn read_dir_bounded(
    dir: &Path,
    label: &str,
    max_entries: usize,
) -> Result<Vec<DirEntry>, String> {
    crate::reject_symlink_ancestors(dir)?;
    if !is_real_dir(dir) {
        return Err(format!("{label} must be a regular non-symlink directory"));
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("Failed reading {label}: {e}"))? {
        if out.len() >= max_entries {
            return Err(format!("{label} exceeds {max_entries} entry limit"));
        }
        let entry = entry.map_err(|e| format!("Failed iterating {label}: {e}"))?;
        out.push(entry);
    }
    out.sort_by_key(DirEntry::file_name);
    Ok(out)
}
