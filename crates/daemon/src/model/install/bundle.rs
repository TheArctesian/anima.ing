//! A default installation contains one flat directory. The digest covers each
//! filename in byte order, NUL, then its SHA-256 bytes. Resolve links to file
//! copies like the unpacker and include CUDA dependencies before computing it.
use daemon_core::model_work::{cause::Cause, releases::catalog::Bundle};
use rustix::fs::{Mode, OFlags};
use sha2::{Digest as _, Sha256};
use std::fs::File;
use std::io::Read as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use crate::model::fetch::hex;

const MAX_FILES: usize = 256;

fn digest(path: &Path, size: u64) -> Option<String> {
    let dir = rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()?;
    let mut files = Vec::new();
    for entry in rustix::fs::Dir::read_from(&dir).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name();
        if matches!(name.to_bytes(), b"." | b"..") {
            continue;
        }
        if files.len() >= MAX_FILES || !name.to_bytes().is_ascii() {
            return None;
        }
        files.push(name.to_owned());
    }
    files.sort_unstable();
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let mut remaining = size;
    let mut tree = Sha256::new();
    let mut buf = vec![0; 64 << 10];
    for name in files {
        let mut file =
            File::from(rustix::fs::openat(&dir, name.as_c_str(), flags, Mode::empty()).ok()?);
        let meta = file.metadata().ok()?;
        if !meta.is_file() || meta.len() > remaining {
            return None;
        }
        let mut hash = Sha256::new();
        loop {
            let count = file.read(&mut buf).ok()?;
            if count == 0 {
                break;
            }
            remaining = remaining.checked_sub(count as u64)?;
            hash.update(buf.get(..count)?);
        }
        tree.update(name.as_bytes_with_nul());
        tree.update(hash.finalize());
    }
    (remaining == 0).then(|| hex(&tree.finalize()))
}

pub(super) fn check(program: &Path, bundle: Bundle) -> Result<(), Cause> {
    let path = program.parent().ok_or(Cause::Checksum)?;
    let root = path.parent().ok_or(Cause::Checksum)?;
    if path
        .file_name()
        .is_none_or(|name| name.as_bytes() != bundle.directory.as_bytes())
        || !root.symlink_metadata().is_ok_and(|m| m.is_dir())
        || digest(path, bundle.bytes).as_deref() != Some(bundle.digest)
    {
        return Err(Cause::Checksum);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn a_cached_bundle_rejects_replacements_links_and_extra_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("bin");
        fs::create_dir(&path).unwrap();
        let program = path.join("llama-server");
        let bundle = Bundle {
            directory: "bin",
            bytes: 4,
            digest: "7915f374144ea5514452ba856baf117520cbdb9fbc0b020dedd6aeab768f7a38",
            dependency: None,
        };
        fs::write(&program, "test").unwrap();
        assert_eq!(check(&program, bundle), Ok(()));
        fs::write(path.join("plugin.so"), "").unwrap();
        assert_eq!(check(&program, bundle), Err(Cause::Checksum));
        fs::remove_file(path.join("plugin.so")).unwrap();
        fs::write(&program, "fake").unwrap();
        assert_eq!(check(&program, bundle), Err(Cause::Checksum));
        fs::remove_file(&program).unwrap();
        fs::write(root.path().join("other"), "test").unwrap();
        symlink("../other", &program).unwrap();
        assert_eq!(check(&program, bundle), Err(Cause::Checksum));
    }
}
