//! The verified download of an update, kept in a file of the app's own folder, so that a crash or a
//! forced quit does not lose it (UPD-003, R-896). The file is only a store: the shell verifies its
//! signature again before it uses the bytes, so a file that changed on the disk is never installed.
//! Neither the path nor the content of the file is logged (LOG-007).

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The folder of the kept download, in the app's own folder of this user.
const FOLDER: &str = "update";
const SUFFIX: &str = ".bundle";
const PARTIAL: &str = ".partial";
/// A version is a name of a file here; a longer one is no version of this app.
const VERSION_LIMIT: usize = 64;

/// The one kept download of this app.
#[derive(Debug, Clone)]
pub struct Kept {
    folder: PathBuf,
}

impl Kept {
    pub fn in_folder(app_folder: &Path) -> Self {
        Self {
            folder: app_folder.join(FOLDER),
        }
    }

    /// The file of `version`, or `None` when the feed's version is not a plain file name.
    fn file(&self, version: &str) -> Option<PathBuf> {
        plain_version(version).then(|| self.folder.join(format!("{version}{SUFFIX}")))
    }

    /// The bytes kept for `version`; `None` when there are none or they cannot be read.
    pub fn read(&self, version: &str) -> Option<Vec<u8>> {
        let file = self.file(version)?;
        let found = fs::symlink_metadata(&file).ok()?;
        if !found.is_file() {
            return None;
        }
        fs::read(file).ok()
    }

    /// Writes the bytes of `version` whole or not at all, then removes each other kept download.
    ///
    /// # Errors
    /// The version is not a file name, or the folder or the file cannot be written.
    pub fn keep(&self, version: &str, bytes: &[u8]) -> io::Result<()> {
        let file = self
            .file(version)
            .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        private_folder(&self.folder)?;
        let partial = file.with_extension(&PARTIAL[1..]);
        let _ = fs::remove_file(&partial);
        write_private(&partial, bytes)?;
        fs::rename(&partial, &file)?;
        self.forget_all_but(Some(&file));
        Ok(())
    }

    /// Removes the kept download of `version`, once it is installed or refused.
    pub fn forget(&self, version: &str) {
        if let Some(file) = self.file(version) {
            let _ = fs::remove_file(file);
        }
    }

    fn forget_all_but(&self, kept: Option<&Path>) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let ours = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(SUFFIX) || name.ends_with(PARTIAL));
            if ours && Some(path.as_path()) != kept {
                let _ = fs::remove_file(path);
            }
        }
    }
}

/// A version from the feed is hostile until it is a plain name: no separator, no `..`, no NUL.
fn plain_version(version: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+');
    !version.is_empty()
        && version.len() <= VERSION_LIMIT
        && !version.starts_with('.')
        && !version.contains("..")
        && version.chars().all(allowed)
}

fn private_folder(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

fn write_private(file: &Path, bytes: &[u8]) -> io::Result<()> {
    use io::Write as _;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut out = options.open(file)?;
    out.write_all(bytes)?;
    out.sync_all()
}

#[cfg(test)]
mod tests {
    use super::{Kept, plain_version};

    #[test]
    fn upd_003_a_kept_download_is_read_back_whole() {
        let app = tempfile::tempdir().unwrap();
        let kept = Kept::in_folder(app.path());
        assert_eq!(kept.read("0.9.1"), None);
        kept.keep("0.9.1", b"signed bundle").unwrap();
        assert_eq!(kept.read("0.9.1").as_deref(), Some(&b"signed bundle"[..]));
        kept.forget("0.9.1");
        assert_eq!(kept.read("0.9.1"), None);
    }

    #[test]
    fn upd_003_a_new_download_takes_the_place_of_the_one_before_and_of_a_partial_write() {
        let app = tempfile::tempdir().unwrap();
        let kept = Kept::in_folder(app.path());
        kept.keep("0.9.1", b"old").unwrap();
        // A crash during a write leaves a partial file; it is never read as a download.
        std::fs::write(app.path().join("update/0.9.2.partial"), b"cut").unwrap();
        assert_eq!(kept.read("0.9.2"), None);
        kept.keep("0.9.2", b"new").unwrap();
        assert_eq!(kept.read("0.9.1"), None);
        assert_eq!(kept.read("0.9.2").as_deref(), Some(&b"new"[..]));
        let left: Vec<_> = std::fs::read_dir(app.path().join("update"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["0.9.2.bundle"]);
    }

    #[cfg(unix)]
    #[test]
    fn upd_003_only_this_user_can_read_the_kept_download() {
        use std::os::unix::fs::PermissionsExt as _;
        let app = tempfile::tempdir().unwrap();
        Kept::in_folder(app.path()).keep("1.0.0", b"x").unwrap();
        let mode = |path: &str| {
            std::fs::metadata(app.path().join(path))
                .unwrap()
                .permissions()
                .mode()
                & 0o777
        };
        assert_eq!(mode("update"), 0o700);
        assert_eq!(mode("update/1.0.0.bundle"), 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn upd_003_a_link_in_the_place_of_the_file_is_not_read() {
        let app = tempfile::tempdir().unwrap();
        let elsewhere = app.path().join("elsewhere");
        std::fs::write(&elsewhere, b"not the download").unwrap();
        std::fs::create_dir(app.path().join("update")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, app.path().join("update/1.0.0.bundle")).unwrap();
        assert_eq!(Kept::in_folder(app.path()).read("1.0.0"), None);
    }

    #[test]
    fn upd_003_a_version_from_the_feed_names_no_other_file() {
        for hostile in [
            "",
            "..",
            "../../x",
            "1.0/../../x",
            "a\\b",
            ".hidden",
            "1.0.0\0",
            "1.0.0 ",
            &"9".repeat(65),
        ] {
            assert!(!plain_version(hostile), "{hostile:?}");
        }
        let app = tempfile::tempdir().unwrap();
        let kept = Kept::in_folder(app.path());
        assert!(kept.keep("../outside", b"x").is_err());
        assert!(!app.path().join("outside.bundle").exists());
        for plain in ["0.8.26", "1.0.0-nightly.20261217", "2.0.0+build.5"] {
            assert!(plain_version(plain), "{plain}");
        }
    }
}
