#![forbid(unsafe_code)]

pub mod core;
#[allow(dead_code)]
#[path = "icons/file_icons.rs"]
pub(crate) mod file_icons;
mod fsio;
#[allow(dead_code)]
#[path = "icons/ir.rs"]
pub(crate) mod ir;
pub mod prangri;
#[allow(dead_code)]
#[path = "icons/trinity_vectors.rs"]
pub(crate) mod trinity_vectors;
#[allow(dead_code)]
#[path = "icons/ui_icons.rs"]
pub(crate) mod ui_icons;

pub(crate) use fsio::{
    apply_unix_nofollow_nonblock, ensure_safe_dir_nofollow, is_symlink_or_reparse,
    is_system_root_symlink, reject_symlink_ancestors, write_atomic_nofollow,
};

use crate::core::edge::{
    BuildManifest, ManifestVal, SiteTarget, resolve_git_sha, resolve_lastmod_date, sha256_hex,
    sha256_hex12, sha256_sri,
};
use crate::core::error::SiteError;
pub use crate::core::pages_deploy::{DeployOptions, DeployReport, deploy_pages};
use crate::core::url::{UrlResolver, compute_asset_versions};
use crate::core::verify::{
    FLAGSHIP_BOOT_JS_GZIP_HARD_CAP, FLAGSHIP_CSS_GZIP_HARD_CAP, FLAGSHIP_WASM_GZIP_HARD_CAP,
    deterministic_gzip_len, verify_brand_token_parity, verify_doc_headers, verify_plan_dag,
    verify_site_all,
};
use crate::prangri::cli::{BuildOptions, CheckOptions};
use crate::prangri::ingest::ingest_repo;
use crate::prangri::proofs::generate_proofs;
use crate::prangri::routes::{ArcadeAssets, FlagshipAssets, IslandAssets, emit_site};

const FLAGSHIP_CSS: &str = include_str!("../assets/flagship.css");
use crate::prangri::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_STAGED_ASSET_BYTES: usize = 32 * 1024 * 1024;

pub(crate) fn read_regular_asset_capped(path: &Path, label: &str) -> Result<Vec<u8>, SiteError> {
    fsio::read_regular_bytes_capped(path, MAX_STAGED_ASSET_BYTES as u64, label)
}

fn stage_arcade_assets(arcade_dir: &Path, out_dir: &Path) -> Result<ArcadeAssets, SiteError> {
    let wasm_src = arcade_dir.join("pn_arcade.wasm");
    let boot_src = arcade_dir.join("boot.js");
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "arcade WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "arcade boot.js")?;
    let dst_dir = out_dir.join("assets/arcade");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join("pn_arcade.wasm"), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join("boot.js"), &boot_bytes)?;
    Ok(ArcadeAssets {
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: deterministic_gzip_len(&wasm_bytes)?,
        boot_js_gzip_bytes: deterministic_gzip_len(&boot_bytes)?,
    })
}

fn stage_island_assets(island_dir: &Path, out_dir: &Path) -> Result<IslandAssets, SiteError> {
    let wasm_src = island_dir.join("pn_island.wasm");
    let boot_src = island_dir.join("boot.js");
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "island WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "island boot.js")?;
    let wasm_name = format!("{}-pn_island.wasm", sha256_hex12(&wasm_bytes));
    let boot_name = format!("{}-pn_island.js", sha256_hex12(&boot_bytes));
    let dst_dir = out_dir.join("assets/islands");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join(&wasm_name), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join(&boot_name), &boot_bytes)?;
    Ok(IslandAssets {
        wasm_rel: format!("islands/{wasm_name}"),
        boot_rel: format!("islands/{boot_name}"),
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: deterministic_gzip_len(&wasm_bytes)?,
        boot_js_gzip_bytes: deterministic_gzip_len(&boot_bytes)?,
    })
}

fn stage_flagship_assets(flagship_dir: &Path, out_dir: &Path) -> Result<FlagshipAssets, SiteError> {
    let wasm_src = flagship_dir.join("pn_flagship.wasm");
    let boot_src = flagship_dir.join("boot.js");
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "flagship WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "flagship boot.js")?;
    let wasm_gz = deterministic_gzip_len(&wasm_bytes)?;
    if wasm_gz > FLAGSHIP_WASM_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "pn_flagship.wasm gzip {wasm_gz} B exceeds {FLAGSHIP_WASM_GZIP_HARD_CAP} B cap."
        )));
    }
    let boot_gz = deterministic_gzip_len(&boot_bytes)?;
    if boot_gz > FLAGSHIP_BOOT_JS_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "flagship boot.js gzip {boot_gz} B exceeds {FLAGSHIP_BOOT_JS_GZIP_HARD_CAP} B cap."
        )));
    }
    let css_gz = deterministic_gzip_len(FLAGSHIP_CSS.as_bytes())?;
    if css_gz > FLAGSHIP_CSS_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "flagship.css gzip {css_gz} B exceeds {FLAGSHIP_CSS_GZIP_HARD_CAP} B cap."
        )));
    }
    let wasm_name = format!("{}-pn_flagship.wasm", sha256_hex12(&wasm_bytes));
    let boot_name = format!("{}-pn_flagship.js", sha256_hex12(&boot_bytes));
    let dst_dir = out_dir.join("assets/flagship");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join(&wasm_name), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join(&boot_name), &boot_bytes)?;
    crate::prangri::theme::write_hashed_css_asset(
        &out_dir.join("assets"),
        "flagship",
        FLAGSHIP_CSS.as_bytes(),
    )?;
    Ok(FlagshipAssets {
        wasm_rel: format!("flagship/{wasm_name}"),
        boot_rel: format!("flagship/{boot_name}"),
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: wasm_gz,
        boot_js_gzip_bytes: boot_gz,
    })
}

fn prepare_clean_output_dir(out_dir: &Path) -> Result<(), SiteError> {
    reject_symlink_ancestors(out_dir)?;
    match fs::symlink_metadata(out_dir) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                return Err(SiteError::InvalidInput(format!(
                    "Refusing to remove symlink or non-directory output path '{}'.",
                    out_dir.display()
                )));
            }
            fs::remove_dir_all(out_dir)?;
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(SiteError::Io(err)),
    }
    ensure_safe_dir_nofollow(out_dir)
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    if opts.target == SiteTarget::GhPages
        && (opts.arcade_dir.is_some() || opts.island_dir.is_some() || opts.flagship_dir.is_some())
    {
        return Err(SiteError::CliUsage(
            "gh-pages target is strictly 0 B JS / 0 B WASM and cannot use --arcade-dir, --island-dir, or --flagship-dir."
                .to_owned(),
        ));
    }
    let data = ingest_repo(&opts.repo)?;
    verify_plan_dag(&data.plan_nodes)?;
    verify_doc_headers(&data.principle_docs)?;
    verify_doc_headers(&data.design_docs)?;
    verify_doc_headers(&data.spec_docs)?;
    verify_doc_headers(&data.adr_docs)?;
    verify_doc_headers(&data.feature_docs)?;
    verify_doc_headers(&data.brand_docs)?;
    verify_doc_headers(&data.dossier_docs)?;
    verify_doc_headers(&data.research_docs)?;
    verify_doc_headers(&data.learn_docs)?;
    verify_brand_token_parity(&opts.repo, &data.themes)?;
    crate::prangri::narratives::validate_game_narratives(&opts.repo)?;

    prepare_clean_output_dir(&opts.out)?;

    write_theme_and_assets(
        &opts.repo,
        &opts.out,
        &data.themes,
        opts.target,
        opts.fonts_dir.as_deref(),
    )?;
    let proofs = generate_proofs(&opts.out)?;
    crate::core::og::write_route_og_cards(&opts.out)?;
    crate::core::og::write_favicons_from_repo(&opts.repo, &opts.out)?;
    let arcade = match opts.arcade_dir.as_deref() {
        Some(dir) => Some(stage_arcade_assets(dir, &opts.out)?),
        None => None,
    };
    let island = match (opts.target, opts.island_dir.as_deref()) {
        (SiteTarget::Website, Some(dir)) => Some(stage_island_assets(dir, &opts.out)?),
        _ => None,
    };
    let flagship = match (opts.target, opts.flagship_dir.as_deref()) {
        (SiteTarget::Website, Some(dir)) => Some(stage_flagship_assets(dir, &opts.out)?),
        _ => None,
    };

    // Compute asset version hashes AFTER proofs, CSS, arcade, island, and flagship assets are emitted.
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver =
        UrlResolver::new(&opts.origin, &opts.base_path).with_asset_versions(asset_versions);
    let git_sha = resolve_git_sha(&opts.repo);
    let (lastmod_date, lastmod_source) = resolve_lastmod_date(&opts.repo, &data.changelog_md);

    let route_count = emit_site(
        &data,
        &proofs,
        opts.target,
        &resolver,
        &git_sha,
        &lastmod_date,
        arcade.as_ref(),
        island.as_ref(),
        flagship.as_ref(),
        &opts.out,
    )?;
    prune_unreferenced_brand_assets(&opts.out)?;

    let stats = verify_site_all(
        &opts.repo,
        &opts.out,
        &resolver.base_path,
        arcade.is_some(),
        island.is_some(),
        flagship.is_some(),
        opts.target,
    )?;

    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count() as u64;
    let gates_total = proofs.gate_report.gates.len() as u64;

    let mut proof_digests = String::from("{");
    for (idx, p) in proofs.artifacts.iter().enumerate() {
        if idx > 0 {
            proof_digests.push_str(", ");
        }
        proof_digests.push_str(&format!(
            "\"{}\": {{\"width\": {}, \"height\": {}, \"bytes\": {}, \"fnv1a64\": \"{}\"}}",
            p.filename, p.width, p.height, p.bytes, p.fnv1a64
        ));
    }
    proof_digests.push('}');

    let mut extras = BTreeMap::new();
    extras.insert("pillar".to_owned(), ManifestVal::Str("prangri".to_owned()));
    extras.insert(
        "design_system_version".to_owned(),
        ManifestVal::Str("editorial-v3".to_owned()),
    );
    extras.insert(
        "webfont_mode".to_owned(),
        ManifestVal::Str("editorial-system".to_owned()),
    );
    extras.insert("webfont_total_bytes".to_owned(), ManifestVal::Int(0));
    extras.insert(
        "license".to_owned(),
        ManifestVal::Str("Apache-2.0".to_owned()),
    );
    extras.insert("maturity".to_owned(), ManifestVal::Str("pre_ga".to_owned()));
    extras.insert(
        "rss_path".to_owned(),
        ManifestVal::Str("/rss.xml".to_owned()),
    );
    extras.insert(
        "llms_path".to_owned(),
        ManifestVal::Str("/llms.txt".to_owned()),
    );
    extras.insert("json_ld_enabled".to_owned(), ManifestVal::Bool(true));
    extras.insert(
        "lastmod_source".to_owned(),
        ManifestVal::Str(lastmod_source.to_owned()),
    );
    extras.insert(
        "target".to_owned(),
        ManifestVal::Str(opts.target.as_str().to_owned()),
    );
    extras.insert(
        "security_header_mode".to_owned(),
        ManifestVal::Str(opts.target.security_header_mode().to_owned()),
    );
    if let Some(a) = &arcade {
        extras.insert(
            "arcade_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(a.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "arcade_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(a.boot_js_gzip_bytes as u64),
        );
    }
    if let Some(i) = &island {
        extras.insert(
            "island_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(i.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "island_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(i.boot_js_gzip_bytes as u64),
        );
    }
    if let Some(f) = &flagship {
        extras.insert(
            "flagship_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(f.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "flagship_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(f.boot_js_gzip_bytes as u64),
        );
    }
    extras.insert(
        "crate_count".to_owned(),
        ManifestVal::Int(data.crates.len() as u64),
    );
    extras.insert(
        "g13_states_checked".to_owned(),
        ManifestVal::Int(proofs.g13_audit.states_checked as u64),
    );
    extras.insert(
        "g13_min_fg_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_fg_canvas_ratio),
    );
    extras.insert(
        "g13_min_capsule_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_capsule_ratio),
    );
    extras.insert("gates_passed".to_owned(), ManifestVal::Int(gates_passed));
    extras.insert("gates_total".to_owned(), ManifestVal::Int(gates_total));
    extras.insert(
        "proof_artifacts".to_owned(),
        ManifestVal::RawJson(proof_digests),
    );

    let manifest = BuildManifest {
        git_sha,
        version: data.version,
        origin: resolver.origin,
        base_path: if resolver.base_path.is_empty() {
            "/".to_owned()
        } else {
            resolver.base_path
        },
        route_count,
        js_file_count: stats.js_file_count,
        wasm_file_count: stats.wasm_file_count,
        max_page_gzip_bytes: stats.max_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        broken_link_count: stats.broken_link_count,
        nx_css_sha256: sha256_hex(crate::prangri::theme::NX_CSS.as_bytes()),
        tier1_js_bytes: stats.tier1_js_bytes,
        css_assets: stats.css_assets,
        extras,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

pub fn check_site(opts: &CheckOptions) -> Result<BuildManifest, SiteError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let owned_temp;
    let out_dir = match &opts.out {
        Some(path) => path.clone(),
        None => {
            let seq = fsio::next_temp_seq();
            owned_temp = std::env::temp_dir().join(format!(
                "pn-site-check-{}-{nanos}-{seq}",
                std::process::id()
            ));
            owned_temp
        }
    };
    let build_opts = BuildOptions {
        repo: opts.repo.clone(),
        out: out_dir.clone(),
        origin: opts.origin.clone(),
        base_path: opts.base_path.clone(),
        arcade_dir: opts.arcade_dir.clone(),
        island_dir: opts.island_dir.clone(),
        flagship_dir: opts.flagship_dir.clone(),
        fonts_dir: opts.fonts_dir.clone(),
        target: opts.target,
    };
    let manifest = build_site(&build_opts)?;
    if opts.out.is_none() {
        let _ = fs::remove_dir_all(&out_dir);
    }
    Ok(manifest)
}

#[cfg(all(test, unix))]
mod lib_hardening_tests {
    use super::*;

    #[test]
    fn ensure_safe_dir_nofollow_rejects_symlink_ancestors() {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!("pn-site-lib-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        let link = base.join("link");
        let _ = fs::create_dir_all(&real);
        let _ = symlink(&real, &link);

        assert!(fs::symlink_metadata(&link).is_ok_and(|m| is_symlink_or_reparse(&m)));
        assert!(ensure_safe_dir_nofollow(&link.join("nested")).is_err());
        assert!(!real.join("nested").exists());

        let existing_sub = real.join("existing_sub");
        let _ = fs::create_dir_all(&existing_sub);
        let secret = existing_sub.join("keep.txt");
        let _ = fs::write(&secret, b"keep");
        assert!(prepare_clean_output_dir(&link.join("existing_sub")).is_err());
        assert_eq!(fs::read(&secret).ok().as_deref(), Some(&b"keep"[..]));
        assert!(read_regular_asset_capped(&link.join("existing_sub/keep.txt"), "asset").is_err());
        assert!(write_atomic_nofollow(&link.join("existing_sub/out.bin"), b"nope").is_err());
        let _ = fs::remove_dir_all(&base);
    }
}
