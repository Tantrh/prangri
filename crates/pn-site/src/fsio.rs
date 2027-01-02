//! Canonical fail-closed Unix open flags and Windows reparse-point guards.

use crate::core::error::SiteError;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn next_temp_seq() -> u64 {
    TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn next_temp_seq_peek() -> u64 {
    TEMP_COUNTER.load(Ordering::Relaxed)
}

#[cfg(unix)]
pub(crate) const fn unix_o_nofollow() -> Option<i32> {
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        Some(0o100000)
    }
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "riscv64",
            target_arch = "riscv32",
            target_arch = "loongarch64",
            target_arch = "s390x"
        )
    ))]
    {
        Some(0x2_0000)
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        Some(0x0100)
    }
    #[cfg(not(any(
        all(
            target_os = "linux",
            any(
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "powerpc",
                target_arch = "powerpc64",
                target_arch = "x86_64",
                target_arch = "x86",
                target_arch = "riscv64",
                target_arch = "riscv32",
                target_arch = "loongarch64",
                target_arch = "s390x"
            )
        ),
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )))]
    {
        None
    }
}

#[cfg(unix)]
pub(crate) const fn unix_o_nonblock() -> Option<i32> {
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "riscv64",
            target_arch = "riscv32",
            target_arch = "loongarch64",
            target_arch = "s390x",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        Some(0x0800)
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        Some(0x0004)
    }
    #[cfg(not(any(
        all(
            target_os = "linux",
            any(
                target_arch = "x86_64",
                target_arch = "x86",
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "riscv64",
                target_arch = "riscv32",
                target_arch = "loongarch64",
                target_arch = "s390x",
                target_arch = "powerpc",
                target_arch = "powerpc64"
            )
        ),
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )))]
    {
        None
    }
}

pub(crate) fn apply_unix_nofollow_nonblock(opts: &mut OpenOptions) -> Result<(), SiteError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let (Some(nofollow), Some(nonblock)) = (unix_o_nofollow(), unix_o_nonblock()) else {
            return Err(SiteError::SecurityViolation(
                "Unsupported Unix target lacks verified O_NOFOLLOW/O_NONBLOCK flags.".to_owned(),
            ));
        };
        opts.custom_flags(nofollow | nonblock);
    }
    #[cfg(not(unix))]
    {
        let _ = opts;
    }
    Ok(())
}

pub(crate) fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

pub(crate) fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

pub(crate) fn reject_symlink_dir(dir: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                return Err(SiteError::SecurityViolation(format!(
                    "Refusing symlink or non-directory '{}'.",
                    dir.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SiteError::Io(err)),
    }
}

pub(crate) fn reject_symlink_ancestors(dir: &Path) -> Result<(), SiteError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty()
            || ancestor.parent().is_none()
            || is_system_root_symlink(ancestor)
        {
            continue;
        }
        reject_symlink_dir(ancestor)?;
    }
    Ok(())
}

pub(crate) fn verify_existing_real_dir(dir: &Path) -> Result<(), SiteError> {
    reject_symlink_ancestors(dir)?;
    if is_system_root_symlink(dir) {
        let meta = fs::metadata(dir)?;
        if !meta.file_type().is_dir() {
            return Err(SiteError::SecurityViolation(format!(
                "Refusing non-directory '{}'.",
                dir.display()
            )));
        }
        return Ok(());
    }
    let meta = fs::symlink_metadata(dir)?;
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
        return Err(SiteError::SecurityViolation(format!(
            "Refusing symlink or non-directory '{}'.",
            dir.display()
        )));
    }
    Ok(())
}

pub(crate) fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), SiteError> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(_) => {
                verify_existing_real_dir(cur)?;
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                to_create.push(cur.to_path_buf());
                match cur.parent() {
                    Some(parent) if !parent.as_os_str().is_empty() && parent != cur => {
                        cur = parent;
                    }
                    _ => break,
                }
            }
            Err(err) => return Err(SiteError::Io(err)),
        }
    }
    for sub in to_create.into_iter().rev() {
        match fs::create_dir(&sub) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(SiteError::Io(err)),
        }
        verify_existing_real_dir(&sub)?;
    }
    verify_existing_real_dir(dir)
}

pub(crate) fn check_regular_target_or_missing(path: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                return Err(SiteError::SecurityViolation(format!(
                    "Refusing to overwrite symlink or non-regular '{}'.",
                    path.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SiteError::Io(err)),
    }
}

pub(crate) fn read_regular_bytes_capped(
    path: &Path,
    max_bytes: u64,
    label: &str,
) -> Result<Vec<u8>, SiteError> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        reject_symlink_ancestors(parent)?;
    }
    let pre = fs::symlink_metadata(path)?;
    if is_symlink_or_reparse(&pre) || !pre.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "{label} '{}' must be a regular non-symlink file.",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    apply_unix_nofollow_nonblock(&mut opts)?;
    let file = opts.open(path)?;
    let post = file.metadata()?;
    if is_symlink_or_reparse(&post) || !post.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "{label} '{}' is not a regular file.",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if pre.dev() != post.dev() || pre.ino() != post.ino() {
            return Err(SiteError::SecurityViolation(format!(
                "{label} '{}' changed identity while opening.",
                path.display()
            )));
        }
    }
    if post.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "{label} '{}' exceeds {max_bytes} byte limit.",
            path.display()
        )));
    }
    let cap = max_bytes.saturating_add(1);
    let mut buf = Vec::with_capacity((post.len() as usize).min(max_bytes as usize));
    file.take(cap).read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "{label} '{}' exceeds {max_bytes} byte limit.",
            path.display()
        )));
    }
    Ok(buf)
}

pub(crate) fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        ensure_safe_dir_nofollow(parent)?;
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path.file_name().and_then(|s| s.to_str()).unwrap_or("asset");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = next_temp_seq();
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o644);
        }
        apply_unix_nofollow_nonblock(&mut opts)?;
        match opts.open(&tmp) {
            Ok(file) => {
                opened = Some((tmp, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(SiteError::Io(err)),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(SiteError::InvalidInput(format!(
            "Failed allocating unique temp file for '{}'.",
            path.display()
        )));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "temp file is not regular",
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    if let Err(err) = reject_symlink_ancestors(parent) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = check_regular_target_or_missing(path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_fsio_helpers_classify_regular_paths_and_unix_flags() -> Result<(), String> {
        #[cfg(unix)]
        {
            let nf = unix_o_nofollow().ok_or_else(|| "expected verified O_NOFOLLOW".to_owned())?;
            let nb = unix_o_nonblock().ok_or_else(|| "expected verified O_NONBLOCK".to_owned())?;
            assert_ne!(nf, 0);
            assert_ne!(nb, 0);
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        apply_unix_nofollow_nonblock(&mut opts).map_err(|e| e.to_string())?;

        let base = std::env::temp_dir().join(format!("pn-site-fsio-reg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let file_path = base.join("sample.txt");
        fs::write(&file_path, b"ok").map_err(|e| e.to_string())?;

        let dir_meta = fs::symlink_metadata(&base).map_err(|e| e.to_string())?;
        let file_meta = fs::symlink_metadata(&file_path).map_err(|e| e.to_string())?;
        assert!(!is_symlink_or_reparse(&dir_meta));
        assert!(!is_symlink_or_reparse(&file_meta));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn is_symlink_or_reparse_detects_unix_symlinks() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!("pn-site-fsio-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let target = base.join("target.txt");
        let link = base.join("link.txt");
        fs::write(&target, b"ok").map_err(|e| e.to_string())?;
        symlink(&target, &link).map_err(|e| e.to_string())?;

        let link_meta = fs::symlink_metadata(&link).map_err(|e| e.to_string())?;
        assert!(is_symlink_or_reparse(&link_meta));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn canonical_fsio_rejects_symlinks_oversize_and_retries_stale_temp() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!(
            "pn-site-fsio-unified-{}-{}",
            std::process::id(),
            next_temp_seq()
        ));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        fs::create_dir_all(&real).map_err(|e| e.to_string())?;
        let sym_dir = base.join("sym-dir");
        symlink(&real, &sym_dir).map_err(|e| e.to_string())?;

        // Oversize read cap & symlink guards on read_regular_bytes_capped.
        let file = real.join("data.bin");
        fs::write(&file, b"0123456789").map_err(|e| e.to_string())?;
        assert_eq!(
            read_regular_bytes_capped(&file, 10, "data").map_err(|e| e.to_string())?,
            b"0123456789"
        );
        assert!(read_regular_bytes_capped(&file, 9, "data").is_err());
        assert!(read_regular_bytes_capped(&sym_dir.join("data.bin"), 10, "data").is_err());
        let sym_file = real.join("sym.bin");
        symlink(&file, &sym_file).map_err(|e| e.to_string())?;
        assert!(read_regular_bytes_capped(&sym_file, 10, "data").is_err());

        // Symlink target and symlink parent rejected on write_atomic_nofollow.
        assert!(write_atomic_nofollow(&sym_file, b"bad").is_err());
        assert!(write_atomic_nofollow(&sym_dir.join("out.bin"), b"bad").is_err());

        // Stale temp file collision retry.
        let target = real.join("retry.bin");
        let peek = next_temp_seq_peek();
        let pid = std::process::id();
        for offset in 0..4u64 {
            let stale = real.join(format!(".retry.bin.tmp.{pid}.{}", peek + offset));
            fs::write(&stale, b"stale").map_err(|e| e.to_string())?;
        }
        write_atomic_nofollow(&target, b"fresh").map_err(|e| e.to_string())?;
        assert_eq!(fs::read(&target).map_err(|e| e.to_string())?, b"fresh");

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
