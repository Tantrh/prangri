//! Validates `CHANGELOG.md`, `CHANGELOG.d/` fragments, and folds fragments into `## [Unreleased]`.

use crate::{collect_files_with_ext, read_version};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

const ALLOWED_SECTIONS: &[&str] = &["Added", "Changed", "Fixed", "Removed", "Security"];
const MAX_CHANGELOG_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FRAGMENT_BYTES: u64 = 512 * 1024;

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_file())
}

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    crate::fsio::read_regular_utf8_capped(path, max_bytes)
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    crate::fsio::write_regular_atomic_nofollow(path, bytes)
}

fn remove_regular_fragment(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        crate::reject_symlink_ancestors(parent)?;
    }
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed inspecting '{}': {e}", path.display()))?;
    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    fs::remove_file(path)
        .map_err(|e| format!("Failed removing folded fragment '{}': {e}", path.display()))
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let changelog_raw =
        read_regular_utf8_capped(&repo_root.join("CHANGELOG.md"), MAX_CHANGELOG_BYTES)
            .map_err(|e| format!("Failed reading CHANGELOG.md: {e}"))?;
    let expected_ver = format!("## [{version}]");
    let dir = repo_root.join("CHANGELOG.d");
    let mut errors = Vec::new();

    if !is_real_dir(&dir) {
        return Err("Missing CHANGELOG.d/ directory.".to_owned());
    }
    if !is_real_file(&dir.join("README.md")) {
        errors.push("Missing CHANGELOG.d/README.md.".to_owned());
    }
    if !changelog_raw.contains(&expected_ver) && !changelog_raw.contains("## [Unreleased]") {
        errors.push(format!(
            "CHANGELOG.md missing version section '{expected_ver}' or '## [Unreleased]'."
        ));
    }

    let files = collect_files_with_ext(&dir, "md")?;
    let mut fragments = 0usize;
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "README.md" {
            continue;
        }
        fragments += 1;
        let text = read_regular_utf8_capped(&path, MAX_FRAGMENT_BYTES)
            .map_err(|e| format!("Failed reading 'CHANGELOG.d/{name}': {e}"))?;
        validate_fragment(name, &text, &mut errors);
    }

    if !errors.is_empty() {
        return Err(format!(
            "changelog check failed with {} error(s):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!("OK: changelog check passed (VERSION={version}, {fragments} fragment(s)).");
    Ok(())
}

pub fn fold(repo_root: &Path) -> Result<(), String> {
    let dir = repo_root.join("CHANGELOG.d");
    if !is_real_dir(&dir) {
        return Err("Missing CHANGELOG.d/ directory.".to_owned());
    }
    let mut fragments = collect_files_with_ext(&dir, "md")?;
    fragments.retain(|p| p.file_name().and_then(|n| n.to_str()) != Some("README.md"));
    if fragments.is_empty() {
        println!("OK: changelog fold found 0 fragments (no-op).");
        return Ok(());
    }

    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in &fragments {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.md");
        if !is_valid_fragment_name(name) {
            return Err(format!(
                "CHANGELOG.d/{name}: invalid fragment filename; expected YYYYMMDD-<slug>.md."
            ));
        }
        let body = read_regular_utf8_capped(path, MAX_FRAGMENT_BYTES)
            .map_err(|e| format!("Failed reading 'CHANGELOG.d/{name}': {e}"))?;
        let sections =
            parse_fragment_sections(&body).map_err(|msg| format!("CHANGELOG.d/{name}: {msg}"))?;
        for (sec, items) in sections {
            grouped.entry(sec).or_default().extend(items);
        }
    }

    let changelog_path = repo_root.join("CHANGELOG.md");
    let existing = read_regular_utf8_capped(&changelog_path, MAX_CHANGELOG_BYTES)
        .map_err(|e| format!("Failed reading CHANGELOG.md: {e}"))?;

    let mut block = String::from("## [Unreleased]\n");
    for sec in ALLOWED_SECTIONS {
        if let Some(items) = grouped.get(*sec) {
            block.push_str(&format!("\n### {sec}\n\n"));
            for item in items {
                block.push_str(item);
                block.push('\n');
            }
        }
    }
    block.push('\n');

    let updated = if existing.contains("## [Unreleased]") {
        let mut out = String::new();
        let mut inserted = false;
        for line in existing.lines() {
            out.push_str(line);
            out.push('\n');
            if !inserted && line.trim() == "## [Unreleased]" {
                out.push('\n');
                for sec in ALLOWED_SECTIONS {
                    if let Some(items) = grouped.get(*sec) {
                        out.push_str(&format!("### {sec}\n\n"));
                        for item in items {
                            out.push_str(item);
                            out.push('\n');
                        }
                        out.push('\n');
                    }
                }
                inserted = true;
            }
        }
        out
    } else if let Some(pos) = existing.find("\n## [") {
        format!("{}\n{}{}", &existing[..pos], block, &existing[pos + 1..])
    } else {
        format!("{}\n\n{block}", existing.trim_end())
    };

    write_atomic_nofollow(&changelog_path, updated.as_bytes())
        .map_err(|e| format!("Failed writing CHANGELOG.md: {e}"))?;
    for path in &fragments {
        remove_regular_fragment(path)?;
    }
    println!(
        "OK: changelog fold merged {} fragment(s) into CHANGELOG.md.",
        fragments.len()
    );
    Ok(())
}

pub fn validate_fragment(name: &str, text: &str, errors: &mut Vec<String>) {
    if !is_valid_fragment_name(name) {
        errors.push(format!(
            "CHANGELOG.d/{name}: name must match YYYYMMDD-<slug>.md (lowercase ASCII, digits, hyphens)."
        ));
    }
    if let Err(msg) = parse_fragment_sections(text) {
        errors.push(format!("CHANGELOG.d/{name}: {msg}"));
    }
}

pub fn parse_fragment_sections(body: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    for (idx, line) in body.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("<<<<<<<")
            || trimmed.starts_with("=======")
            || trimmed.starts_with(">>>>>>>")
        {
            return Err(format!("line {}: merge conflict marker found.", idx + 1));
        }
    }

    let mut current: Option<&str> = None;
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("### ") {
            let name = heading.trim();
            if let Some(&allowed) = ALLOWED_SECTIONS.iter().find(|s| **s == name) {
                current = Some(allowed);
            } else {
                return Err(format!(
                    "unsupported section '### {name}'; allowed: {}.",
                    ALLOWED_SECTIONS.join(", ")
                ));
            }
        } else if trimmed.starts_with("* ") || trimmed.starts_with("- ") {
            let Some(sec) = current else {
                return Err("bullet line appears before a '### <Section>' heading.".to_owned());
            };
            sections
                .entry(sec.to_owned())
                .or_default()
                .push(trimmed.to_owned());
        }
    }
    if sections.is_empty() {
        return Err("missing at least one '### <Section>' with a bullet item.".to_owned());
    }
    Ok(sections)
}

fn is_valid_fragment_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    if bytes.len() < 10 || bytes[8] != b'-' {
        return false;
    }
    if !bytes[..8].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let slug = &bytes[9..];
    !slug.is_empty()
        && !slug.starts_with(b"-")
        && !slug.ends_with(b"-")
        && slug
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn temp_dir(label: &str) -> std::path::PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-changelog-{label}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(dir.join("CHANGELOG.d"));
        dir
    }

    #[test]
    fn check_and_fold_atomic_roundtrip_and_oversize_rejection() {
        let dir = temp_dir("roundtrip");
        assert!(fs::write(dir.join("VERSION"), "0.1.0\n").is_ok());
        assert!(fs::write(dir.join("CHANGELOG.md"), "# Changelog\n\n## [Unreleased]\n").is_ok());
        assert!(fs::write(dir.join("CHANGELOG.d/README.md"), "# Fragments\n").is_ok());
        let frag = dir.join("CHANGELOG.d/20261224-test-fix.md");
        assert!(fs::write(&frag, "### Fixed\n\n- Hardened changelog I/O.\n").is_ok());

        assert!(check(&dir).is_ok());
        assert!(fold(&dir).is_ok());
        assert!(!frag.exists());
        let body = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap_or_default();
        assert!(body.contains("Hardened changelog I/O."));

        let oversize = "a".repeat((MAX_FRAGMENT_BYTES as usize) + 16);
        let big = dir.join("CHANGELOG.d/20261224-oversize.md");
        assert!(fs::write(&big, oversize).is_ok());
        let err = check(&dir).err().unwrap_or_default();
        assert!(err.contains("exceeds"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_changelog() {
        use std::os::unix::fs::symlink;
        let dir = temp_dir("symlink");
        assert!(fs::write(dir.join("VERSION"), "0.1.0\n").is_ok());
        assert!(fs::write(dir.join("CHANGELOG.d/README.md"), "# Fragments\n").is_ok());
        let real = dir.join("real.md");
        assert!(fs::write(&real, "# Changelog\n\n## [Unreleased]\n").is_ok());
        assert!(symlink(&real, dir.join("CHANGELOG.md")).is_ok());

        assert!(check(&dir).is_err());
        assert!(write_atomic_nofollow(&dir.join("CHANGELOG.md"), b"new").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn remove_regular_fragment_rejects_symlink_and_removes_file() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let dir = temp_dir("rm-frag");
        let target = dir.join("target.md");
        let link = dir.join("link.md");
        fs::write(&target, b"keep").map_err(|e| e.to_string())?;
        symlink(&target, &link).map_err(|e| e.to_string())?;

        assert!(remove_regular_fragment(&link).is_err());
        assert_eq!(fs::read(&target).map_err(|e| e.to_string())?, b"keep");

        remove_regular_fragment(&target)?;
        assert!(!target.exists());
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
