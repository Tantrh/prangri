//! Validates `.srx/gates.yaml` against `crates/pn-shell/src/gates/` and local evidence paths.

use std::fs;
use std::path::{Component, Path};

use crate::fsio::read_regular_utf8_capped;

mod assurance;
mod publish;
mod registry;

#[cfg(test)]
use assurance::PORTABLE_RUNTIME_CRATES;
use assurance::walk_allow_unsafe_rs;
pub use assurance::{check_assurance_ffi_boundary, check_assurance_liveness_wiring};
#[cfg(test)]
use publish::UNPUBLISHED_CRATES;
pub use publish::{
    check_crate_publish_workflows, check_desktop_preview_boundary, check_unpublished_boundary,
    crate_publish_workflow_errors,
};
pub use registry::{check_release_registry_disclosure, release_registry_errors};

const EXPECTED_LIVE_GATES: usize = 23;
const EXPECTED_ROADMAP_GATES: usize = 8;
const VALID_STATUSES: &[&str] = &["planned", "scaffold", "harness_ready", "pass", "blocked"];
const MAX_GATE_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_GATE_SCAN_ENTRIES: usize = 16_384;

fn is_real_dir(path: &Path) -> bool {
    crate::reject_symlink_ancestors(path).is_ok()
        && fs::symlink_metadata(path)
            .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .is_none_or(|p| crate::reject_symlink_ancestors(p).is_ok())
        && fs::symlink_metadata(path)
            .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_file())
}

fn is_safe_local_evidence(repo_root: &Path, rel: &str) -> bool {
    if rel.is_empty() || rel.contains('\\') {
        return false;
    }
    let mut saw_component = false;
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(_) => saw_component = true,
            _ => return false,
        }
    }
    if !saw_component {
        return false;
    }
    let full = repo_root.join(rel);
    if full
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .is_some_and(|p| crate::reject_symlink_ancestors(p).is_err())
    {
        return false;
    }
    fs::symlink_metadata(&full).is_ok_and(|m| {
        !crate::is_symlink_or_reparse(&m) && (m.file_type().is_file() || m.file_type().is_dir())
    })
}

#[derive(Debug, Default)]
pub struct GateReport {
    pub live_ids: Vec<String>,
    pub roadmap_ids: Vec<String>,
    pub bad_statuses: Vec<String>,
    pub missing_evidence: Vec<String>,
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    let gates_raw =
        read_regular_utf8_capped(&repo_root.join(".srx/gates.yaml"), MAX_GATE_FILE_BYTES)
            .map_err(|e| format!("Failed reading .srx/gates.yaml: {e}"))?;
    // Hardware gates with a valid Measured record can move from roadmap to live.
    let promoted = crate::evidence::check_repo(repo_root, &gates_raw)?;
    let live = EXPECTED_LIVE_GATES + promoted.len();
    let roadmap = EXPECTED_ROADMAP_GATES - promoted.len();
    let report = inspect_gates(&gates_raw, repo_root);
    if report.live_ids.len() != live || report.roadmap_ids.len() != roadmap {
        return Err(format!(
            ".srx/gates.yaml expected {live} live + {roadmap} roadmap gates, got {} + {}.",
            report.live_ids.len(),
            report.roadmap_ids.len()
        ));
    }
    if !report.bad_statuses.is_empty() {
        return Err(format!(
            ".srx/gates.yaml has invalid status value(s): {}",
            report.bad_statuses.join(", ")
        ));
    }
    if !report.missing_evidence.is_empty() {
        return Err(format!(
            ".srx/gates.yaml references missing local evidence path(s): {}",
            report.missing_evidence.join(", ")
        ));
    }

    let shell_gates_path = repo_root.join("crates/pn-shell/src/gates/mod.rs");
    let shell_gates = read_regular_utf8_capped(&shell_gates_path, MAX_GATE_FILE_BYTES)
        .map_err(|e| format!("Failed reading crates/pn-shell/src/gates/mod.rs: {e}"))?;
    let mut missing_in_code = Vec::new();
    for id in &report.live_ids {
        // A promoted hardware gate has a record, not a CPU gate in pn-shell.
        if promoted.contains(&id.as_str()) {
            continue;
        }
        let needle = format!("\"{id}\"");
        if !shell_gates.contains(&needle) {
            missing_in_code.push(id.clone());
        }
    }
    if !missing_in_code.is_empty() {
        return Err(format!(
            "Live gate ID(s) in .srx/gates.yaml missing from crates/pn-shell/src/gates/mod.rs: {}",
            missing_in_code.join(", ")
        ));
    }

    check_zero_entitlement_boundary(repo_root)?;
    check_assurance_ffi_boundary(repo_root)?;
    check_assurance_liveness_wiring(repo_root)?;
    check_desktop_preview_boundary(repo_root)?;
    check_unpublished_boundary(repo_root)?;
    check_crate_publish_workflows(repo_root)?;
    check_release_registry_disclosure(repo_root)?;

    println!(
        "OK: gates check passed ({} live + {} roadmap gates, all evidence paths valid, zero-entitlement boundary, PN-ASSURE-04 FFI boundary, PN-ASSURE-05 liveness wiring, ADR-0016 desktop preview, unpublished-crate, and crate publish workflow boundaries).",
        report.live_ids.len(),
        report.roadmap_ids.len()
    );
    Ok(())
}

const MAX_WALK_DEPTH: usize = 64;

const PROHIBITED_ENTITLEMENT_TOKENS: &[&str] = &[
    "sharbh-enterprise",
    "check_entitlement",
    "license_expiry",
    "license_key_expired",
    "LicenseEnforcer",
    "MeterUsage",
    "RegisterUsage",
];

pub fn check_zero_entitlement_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    let root_manifest = repo_root.join("Cargo.toml");
    if fs::symlink_metadata(&root_manifest).is_ok() {
        match read_regular_utf8_capped(&root_manifest, MAX_GATE_FILE_BYTES) {
            Ok(text) if text.contains("sharbh-enterprise") => {
                errors
                    .push("Prohibited reference to 'sharbh-enterprise' in Cargo.toml.".to_owned());
            }
            Ok(_) => {}
            Err(e) => errors.push(format!(
                "Zero-entitlement boundary: failed reading Cargo.toml: {e}"
            )),
        }
    }

    let crates_dir = repo_root.join("crates");
    if fs::symlink_metadata(&crates_dir).is_ok() {
        if !is_real_dir(&crates_dir) {
            errors.push(
                "Zero-entitlement boundary: crates/ must be a regular non-symlink directory."
                    .to_owned(),
            );
        } else {
            for manifest in read_crate_manifests(repo_root, &crates_dir, &mut errors) {
                let rel = manifest
                    .strip_prefix(repo_root)
                    .unwrap_or(&manifest)
                    .display();
                match read_regular_utf8_capped(&manifest, MAX_GATE_FILE_BYTES) {
                    Ok(text) if text.contains("sharbh-enterprise") => {
                        errors.push(format!(
                            "Prohibited reference to 'sharbh-enterprise' in {rel}."
                        ));
                    }
                    Ok(_) => {}
                    Err(e) => errors.push(format!(
                        "Zero-entitlement boundary: failed reading {rel}: {e}"
                    )),
                }
            }
            let mut visited = 0usize;
            walk_zero_entitlement_rs(repo_root, &crates_dir, 0, &mut visited, &mut errors);
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

fn read_crate_manifests(
    repo_root: &Path,
    crates_dir: &Path,
    errors: &mut Vec<String>,
) -> Vec<std::path::PathBuf> {
    let mut manifests = Vec::new();
    let entries = match fs::read_dir(crates_dir) {
        Ok(e) => e,
        Err(e) => {
            errors.push(format!(
                "Zero-entitlement boundary: failed reading crates/: {e}"
            ));
            return manifests;
        }
    };
    for entry in entries.take(MAX_GATE_SCAN_ENTRIES).flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(repo_root).unwrap_or(&path).display();
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                errors.push(format!(
                    "Zero-entitlement boundary: failed inspecting '{rel}': {e}"
                ));
                continue;
            }
        };
        if crate::is_symlink_or_reparse(&meta) {
            errors.push(format!(
                "Zero-entitlement boundary: symlink or reparse point rejected in {rel}."
            ));
            continue;
        }
        if meta.is_dir() {
            let manifest = path.join("Cargo.toml");
            if fs::symlink_metadata(&manifest).is_ok() {
                manifests.push(manifest);
            }
        }
    }
    manifests.sort();
    manifests
}

fn walk_zero_entitlement_rs(
    repo_root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    errors: &mut Vec<String>,
) {
    if depth > MAX_WALK_DEPTH || *visited >= MAX_GATE_SCAN_ENTRIES {
        return;
    }
    if !is_real_dir(dir) {
        let rel = dir.strip_prefix(repo_root).unwrap_or(dir).display();
        errors.push(format!(
            "Zero-entitlement boundary: scan directory '{rel}' must be a regular non-symlink directory."
        ));
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            let rel = dir.strip_prefix(repo_root).unwrap_or(dir).display();
            errors.push(format!(
                "Zero-entitlement boundary: failed reading '{rel}': {e}"
            ));
            return;
        }
    };
    let mut paths = Vec::new();
    for entry in entries.flatten() {
        if *visited >= MAX_GATE_SCAN_ENTRIES {
            break;
        }
        *visited += 1;
        paths.push(entry.path());
    }
    paths.sort();

    let self_validator = repo_root.join("crates/pn-xtask/src/gates.rs");
    let self_validator_tests = repo_root.join("crates/pn-xtask/src/gates/tests.rs");
    let crates_dir = repo_root.join("crates");

    for path in paths {
        if path.file_name().and_then(|n| n.to_str()) == Some("target") {
            continue;
        }
        let display = path.strip_prefix(repo_root).unwrap_or(&path).display();
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                errors.push(format!(
                    "Zero-entitlement boundary: failed inspecting '{display}': {e}"
                ));
                continue;
            }
        };
        if crate::is_symlink_or_reparse(&meta) {
            errors.push(format!(
                "Zero-entitlement boundary: symlink or reparse point rejected in {display}."
            ));
            continue;
        }
        if meta.is_dir() {
            walk_zero_entitlement_rs(repo_root, &path, depth + 1, visited, errors);
            continue;
        }
        if !meta.is_file() || path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        if path == self_validator || path == self_validator_tests {
            continue;
        }
        let Ok(rel) = path.strip_prefix(&crates_dir) else {
            continue;
        };
        if !rel.components().any(|c| c.as_os_str() == "src") {
            continue;
        }
        let text = match read_regular_utf8_capped(&path, MAX_GATE_FILE_BYTES) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!(
                    "Zero-entitlement boundary: failed reading {display}: {e}"
                ));
                continue;
            }
        };
        for token in PROHIBITED_ENTITLEMENT_TOKENS {
            if text.contains(token) {
                errors.push(format!(
                    "Prohibited commercial entitlement token '{token}' in {display}."
                ));
            }
        }
    }
}

pub fn inspect_gates(raw: &str, repo_root: &Path) -> GateReport {
    let mut section = "";
    let mut report = GateReport::default();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed == "live_gates:" {
            section = "live";
            continue;
        }
        if trimmed == "roadmap_gates:" {
            section = "roadmap";
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("- id:") {
            let id = val.trim().trim_matches('"').trim_matches('\'').to_owned();
            if section == "live" {
                report.live_ids.push(id);
            } else if section == "roadmap" {
                report.roadmap_ids.push(id);
            }
        } else if let Some(val) = trimmed.strip_prefix("status:") {
            let st = val.trim().trim_matches('"').trim_matches('\'');
            if !VALID_STATUSES.contains(&st) {
                report.bad_statuses.push(st.to_owned());
            }
        } else if let Some(val) = trimmed.strip_prefix("evidence:") {
            let ev = val.trim().trim_matches('"').trim_matches('\'');
            if !ev.starts_with("http://") && !ev.starts_with("https://") {
                let rel = ev.split(" (").next().unwrap_or(ev).trim();
                if !rel.is_empty() && !is_safe_local_evidence(repo_root, rel) {
                    report.missing_evidence.push(rel.to_owned());
                }
            }
        }
    }
    report
}

#[cfg(test)]
#[path = "gates/tests.rs"]
mod zero_entitlement_tests;
