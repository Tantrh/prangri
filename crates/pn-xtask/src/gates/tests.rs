use super::check_zero_entitlement_boundary;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn enforces_zero_entitlement_boundary() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!(
        "pn-ze-test-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let clean_src = dir.join("crates/pn-clean/src");
    let self_src = dir.join("crates/pn-xtask/src");
    fs::create_dir_all(&clean_src)?;
    fs::create_dir_all(&self_src)?;
    fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
    fs::write(
        dir.join("crates/pn-clean/Cargo.toml"),
        "[package]\nname = \"pn-clean\"\n",
    )?;
    fs::write(clean_src.join("lib.rs"), "pub fn ok() -> bool { true }\n")?;
    fs::write(
        self_src.join("gates.rs"),
        "const X: &str = \"sharbh-enterprise check_entitlement MeterUsage\";\n",
    )?;

    assert!(check_zero_entitlement_boundary(&dir).is_ok());

    let foo_src = dir.join("crates/pn-foo/src");
    fs::create_dir_all(&foo_src)?;
    fs::write(
        dir.join("crates/pn-foo/Cargo.toml"),
        "[dependencies]\nsharbh-enterprise = \"0.1\"\n",
    )?;
    fs::write(
        foo_src.join("lib.rs"),
        "pub fn check_entitlement() {}\npub struct MeterUsage;\n",
    )?;

    let err = match check_zero_entitlement_boundary(&dir) {
        Ok(()) => return Err("expected zero-entitlement check to fail".into()),
        Err(e) => e,
    };
    assert_eq!(err.lines().count(), 3, "unexpected errors:\n{err}");

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn read_regular_utf8_capped_enforces_limit_and_rejects_symlinks()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!(
        "pn-gates-cap-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    fs::create_dir_all(&dir)?;
    let f = dir.join("gates.yaml");
    fs::write(&f, "live_gates: []\n")?;
    assert!(super::read_regular_utf8_capped(&f, 64).is_ok());
    assert!(super::read_regular_utf8_capped(&f, 4).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = dir.join("link.yaml");
        symlink(&f, &link)?;
        assert!(super::read_regular_utf8_capped(&link, 64).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn assurance_liveness_wiring_passes_repo_and_flags_missing_fixture()
-> Result<(), Box<dyn std::error::Error>> {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("missing repo root")?;
    assert!(super::check_assurance_liveness_wiring(repo_root).is_ok());

    let dir = std::env::temp_dir().join(format!(
        "pn-assure-05-wire-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let src = dir.join("crates/pn-shell/src");
    fs::create_dir_all(&src)?;
    let err = match super::check_assurance_liveness_wiring(&dir) {
        Ok(()) => return Err("expected DetectorInert error".into()),
        Err(e) => e,
    };
    assert!(err.contains("DetectorInert"), "unexpected error: {err}");
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn assurance_ffi_boundary_passes_repo_and_flags_violations()
-> Result<(), Box<dyn std::error::Error>> {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("missing repo root")?;
    assert!(super::check_assurance_ffi_boundary(repo_root).is_ok());

    let dir = std::env::temp_dir().join(format!(
        "pn-assure-04-ffi-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    for name in super::PORTABLE_RUNTIME_CRATES {
        let src = dir.join("crates").join(name).join("src");
        fs::create_dir_all(&src)?;
        let body = if *name == "pn-core" {
            "pub fn missing_forbid() {}\n"
        } else {
            "#![forbid(unsafe_code)]\n"
        };
        fs::write(src.join("lib.rs"), body)?;
    }
    let ffi_src = dir.join("crates/pn-ffi/src");
    fs::create_dir_all(&ffi_src)?;
    fs::write(ffi_src.join("lib.rs"), "#![deny(unsafe_code)]\n")?;
    fs::write(
        ffi_src.join("host_abi.rs"),
        "pub const MAX_HOST_SURFACE_WIDTH_PX: u32 = 3840;\n\
         pub const MAX_HOST_DISPLAY_OPS: usize = 65536;\n\
         pub const MAX_HOST_GLYPH_ATLAS_BYTES: usize = 1048576;\n\
         pub const MAX_FFI_DISPLAY_OPS: usize = 65536;\n\
         pub const MAX_FFI_SURFACE_DIM_PX: u32 = 16384;\n\
         pub const MAX_FFI_GLYPH_ATLAS_BYTES: usize = 16777216;\n\
         pub fn validate_display_list_cap() {}\n\
         pub fn validate_surface_dims_rgba() {}\n\
         pub fn validate_glyph_atlas_upload_r8() {}\n",
    )?;
    fs::write(
        dir.join("crates/pn-ffi/Cargo.toml"),
        "[features]\ndefault = []\n\n[dependencies]\nfoo = \"0.1\"\n",
    )?;

    let err = match super::check_assurance_ffi_boundary(&dir) {
        Ok(()) => return Err("expected PN-ASSURE-04 boundary check to fail".into()),
        Err(e) => e,
    };
    assert!(err.contains("pn-core/src/lib.rs"), "unexpected:\n{err}");
    assert!(
        err.contains("non-optional default dependency"),
        "unexpected:\n{err}"
    );
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn unpublished_boundary_passes_repo_and_flags_violations() -> Result<(), Box<dyn std::error::Error>>
{
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("missing repo root")?;
    if let Err(e) = super::check_unpublished_boundary(repo_root) {
        return Err(e.into());
    }

    let dir = std::env::temp_dir().join(format!(
        "pn-unpublished-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    for name in super::UNPUBLISHED_CRATES {
        fs::create_dir_all(dir.join("crates").join(name))?;
        fs::write(
            dir.join("crates").join(name).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\npublish = false\n"),
        )?;
    }
    assert!(super::check_unpublished_boundary(&dir).is_ok());
    fs::write(
        dir.join("crates/pn-shell/Cargo.toml"),
        "[package]\nname = \"pn-shell\"\n",
    )?;
    let err = match super::check_unpublished_boundary(&dir) {
        Ok(()) => return Err("expected unpublished boundary check to fail".into()),
        Err(e) => e,
    };
    assert!(
        err.contains("crates/pn-shell/Cargo.toml must keep publish = false"),
        "unexpected:\n{err}"
    );
    assert!(!err.contains("pn-diff"), "unexpected:\n{err}");
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

const GOOD_CI: &str = "jobs:\n  other:\n    runs-on: x\n  crates-publish-dry-run:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo xtask version set 0.1.0-alpha.1\n      - run: cargo publish --workspace --dry-run --allow-dirty\n";

fn good_release() -> String {
    let mut steps = String::new();
    for name in crate::release::PUBLISH_ORDER {
        if *name == "pn-desktop" || *name == "pn-kit" {
            steps.push_str(&format!(
                "          cargo publish --manifest-path crates/{name}/Cargo.toml\n"
            ));
        } else {
            steps.push_str(&format!("          cargo publish -p {name}\n"));
        }
    }
    format!(
        "jobs:\n  plan:\n    runs-on: x\n  publish-crates:\n    if: startsWith(github.ref, 'refs/tags/v0.1.0-alpha.')\n    steps:\n      - env:\n          CARGO_REGISTRY_TOKEN: ${{{{ secrets.CARGO_REGISTRY_TOKEN }}}}\n        run: |\n          [[ \"${{GITHUB_REF}}\" =~ ^refs/tags/v0\\.1\\.0-alpha\\.[0-9]+$ ]] || exit 0\n          [[ -n \"${{CARGO_REGISTRY_TOKEN}}\" ]] || exit 0\n{steps}  later:\n    runs-on: x\n"
    )
}

#[test]
fn crate_publish_workflows_accept_guarded_jobs() {
    let errors = super::crate_publish_workflow_errors(GOOD_CI, &good_release());
    assert!(errors.is_empty(), "unexpected: {errors:?}");
}

#[test]
fn crate_publish_workflows_flag_missing_and_unguarded_jobs() {
    let errors = super::crate_publish_workflow_errors("jobs:\n", "jobs:\n");
    let joined = errors.join("\n");
    assert!(joined.contains("crates-publish-dry-run"), "{joined}");
    assert!(joined.contains("publish-crates"), "{joined}");

    let real_ci = GOOD_CI.replace("--dry-run ", "");
    let joined = super::crate_publish_workflow_errors(&real_ci, &good_release()).join("\n");
    assert!(joined.contains("without --dry-run"), "{joined}");

    let release = good_release();
    let no_token = release.replace("CARGO_REGISTRY_TOKEN", "TOKEN");
    let joined = super::crate_publish_workflow_errors(GOOD_CI, &no_token).join("\n");
    assert!(joined.contains("CARGO_REGISTRY_TOKEN"), "{joined}");

    let no_tag = release.replace("^refs/tags/v0\\.1\\.0-alpha\\.[0-9]+$", "^refs/tags/");
    let joined = super::crate_publish_workflow_errors(GOOD_CI, &no_tag).join("\n");
    assert!(joined.contains("alpha tag"), "{joined}");

    let swapped = release
        .replace("-p pn-core\n", "-p TMP\n")
        .replace("-p pn-layout\n", "-p pn-core\n")
        .replace("-p TMP\n", "-p pn-layout\n");
    let joined = super::crate_publish_workflow_errors(GOOD_CI, &swapped).join("\n");
    assert!(joined.contains("publish order"), "{joined}");

    let dry = release.replace(
        "cargo publish -p pn-seam",
        "cargo publish -p pn-seam --dry-run",
    );
    let joined = super::crate_publish_workflow_errors(GOOD_CI, &dry).join("\n");
    assert!(joined.contains("--dry-run"), "{joined}");
}

#[test]
fn crate_publish_workflows_pass_for_live_repo() -> Result<(), Box<dyn std::error::Error>> {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("missing repo root")?;
    if let Err(e) = super::check_crate_publish_workflows(repo_root) {
        return Err(e.into());
    }
    Ok(())
}

#[test]
fn desktop_preview_boundary_passes_repo_and_flags_violations()
-> Result<(), Box<dyn std::error::Error>> {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("missing repo root")?;
    assert!(super::check_desktop_preview_boundary(repo_root).is_ok());

    let dir = std::env::temp_dir().join(format!(
        "pn-adr16-preview-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let desktop_src = dir.join("crates/pn-desktop/src");
    let kit_src = dir.join("crates/pn-kit/src");
    fs::create_dir_all(&desktop_src)?;
    fs::create_dir_all(&kit_src)?;
    fs::write(dir.join("VERSION"), "0.0.1\n")?;
    fs::write(
        dir.join("crates/pn-desktop/Cargo.toml"),
        "[package]\nname = \"pn-desktop\"\n",
    )?;
    fs::write(desktop_src.join("lib.rs"), "pub fn missing_forbid() {}\n")?;
    fs::write(
        dir.join("crates/pn-kit/Cargo.toml"),
        "[package]\nname = \"pn-kit\"\npublish = false\n\n\
         [features]\ndefault = [\"window\"]\n\n\
         [dependencies]\npn-desktop = { path = \"../pn-desktop\" }\n",
    )?;
    fs::write(
        kit_src.join("lib.rs"),
        "#![forbid(unsafe_code)]\npub use pn_widgets::*;\npub mod internal {}\n",
    )?;
    fs::write(kit_src.join("extra.rs"), "#[allow(unsafe_code)]\n")?;

    let err = match super::check_desktop_preview_boundary(&dir) {
        Ok(()) => return Err("expected ADR-0016 boundary check to fail".into()),
        Err(e) => e,
    };
    for expected in [
        "crates/pn-desktop/src/lib.rs must declare #![forbid(unsafe_code)]",
        "allow(unsafe_code)",
        "must not glob-export pn_widgets::*",
        "default = []",
        "must be optional = true",
        "must keep publish = false",
    ] {
        assert!(
            err.contains(expected),
            "missing '{expected}' in error:\n{err}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn inspect_gates_rejects_traversal_backslash_and_symlinks() -> Result<(), Box<dyn std::error::Error>>
{
    let base = std::env::temp_dir().join(format!(
        "pn-gates-ev-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let repo = base.join("repo");
    let crates = repo.join("crates");
    fs::create_dir_all(&crates)?;
    fs::write(crates.join("ok.rs"), "// ok\n")?;
    let outside = base.join("escape.rs");
    fs::write(&outside, "// outside\n")?;

    let mut yaml = String::from(
        "live_gates:\n\
         - id: G-OK\n  status: pass\n  evidence: \"crates/ok.rs\"\n\
         - id: G-ABS\n  status: pass\n  evidence: \"/etc/hosts\"\n\
         - id: G-TRAV\n  status: pass\n  evidence: \"../escape.rs\"\n\
         - id: G-BACK\n  status: pass\n  evidence: \"crates\\ok.rs\"\n",
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(&outside, crates.join("sym.rs"))?;
        symlink(&crates, repo.join("symdir"))?;
        yaml.push_str(
            "- id: G-SYM\n  status: pass\n  evidence: \"crates/sym.rs\"\n\
             - id: G-SYMDIR\n  status: pass\n  evidence: \"symdir/ok.rs\"\n",
        );
    }

    let report = super::inspect_gates(&yaml, &repo);
    assert!(
        !report.missing_evidence.iter().any(|e| e == "crates/ok.rs"),
        "valid evidence flagged missing: {:?}",
        report.missing_evidence
    );
    for expected in ["/etc/hosts", "../escape.rs", "crates\\ok.rs"] {
        assert!(
            report.missing_evidence.iter().any(|e| e == expected),
            "expected '{expected}' in missing_evidence: {:?}",
            report.missing_evidence
        );
    }
    #[cfg(unix)]
    for expected in ["crates/sym.rs", "symdir/ok.rs"] {
        assert!(
            report.missing_evidence.iter().any(|e| e == expected),
            "expected '{expected}' in missing_evidence: {:?}",
            report.missing_evidence
        );
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[cfg(unix)]
#[test]
fn zero_entitlement_rejects_symlinked_crates_manifest_and_source()
-> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::symlink;

    let base = std::env::temp_dir().join(format!(
        "pn-ze-sym-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let real_crates = base.join("real_crates");
    let root_sym_crates = base.join("repo_sym_crates");
    fs::create_dir_all(&real_crates)?;
    fs::create_dir_all(&root_sym_crates)?;
    symlink(&real_crates, root_sym_crates.join("crates"))?;
    let err = match check_zero_entitlement_boundary(&root_sym_crates) {
        Ok(()) => return Err("accepted symlinked crates/ dir".into()),
        Err(e) => e,
    };
    assert!(err.contains("non-symlink directory"), "unexpected: {err}");

    let root_sym_files = base.join("repo_sym_files");
    let foo_src = root_sym_files.join("crates/pn-foo/src");
    let outside = base.join("outside.rs");
    fs::create_dir_all(&foo_src)?;
    fs::write(&outside, "pub fn ok() {}\n")?;
    symlink(&outside, root_sym_files.join("crates/pn-foo/Cargo.toml"))?;
    symlink(&outside, foo_src.join("evil.rs"))?;
    let err_files = match check_zero_entitlement_boundary(&root_sym_files) {
        Ok(()) => return Err("accepted symlinked manifest and source".into()),
        Err(e) => e,
    };
    assert!(
        err_files.contains("Cargo.toml") && err_files.contains("evil.rs"),
        "unexpected errors:\n{err_files}"
    );

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[cfg(unix)]
#[test]
fn assurance_ffi_boundary_rejects_symlinked_source_file() -> Result<(), Box<dyn std::error::Error>>
{
    use std::os::unix::fs::symlink;

    let base = std::env::temp_dir().join(format!(
        "pn-assure-sym-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    for name in super::PORTABLE_RUNTIME_CRATES {
        let src = base.join("crates").join(name).join("src");
        fs::create_dir_all(&src)?;
        fs::write(src.join("lib.rs"), "#![forbid(unsafe_code)]\n")?;
    }
    let outside = base.join("outside.rs");
    fs::write(&outside, "pub fn ok() {}\n")?;
    symlink(&outside, base.join("crates/pn-core/src/linked.rs"))?;

    let err = match super::check_assurance_ffi_boundary(&base) {
        Ok(()) => return Err("accepted symlinked source file in pn-core".into()),
        Err(e) => e,
    };
    assert!(err.contains("linked.rs"), "unexpected error:\n{err}");

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
