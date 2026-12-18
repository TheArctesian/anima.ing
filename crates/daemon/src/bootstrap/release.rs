//! The release that the bootstrap installs: the record, its signature and the program, from a
//! folder with the layout of the release host (`<target>/<version>/`, ROL-005). The check is that
//! of ROL-010, by this program with the key that it holds, in its order: the signature of the
//! record, then its version, target and program, then the size and the SHA-256 of the file as its
//! bytes are copied. The copy is what is installed, so a later change of the folder has no effect.

pub mod fetch;
pub mod fetched;

use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use release_record::{
    Checked, Expected, FileCheck, MAX_RECORD_BYTES, Program, RECORD_FILE, Refusal, SIGNATURE_FILE,
    Target, Version,
};
use updater_signature::PublicKey;

use super::files;

/// The updater public key of the stable Anima releases: `plugins.updater.pubkey` of
/// `apps/desktop/src-tauri/tauri.conf.json` (a test holds the two equal). It is in the program,
/// not in a file of the machine (ROL-007, ROL-010). The four machines of R-897 are on stable.
#[cfg_attr(
    all(feature = "test-release-key", not(test)),
    expect(dead_code, reason = "a build with the test key trusts only that key")
)]
pub const RELEASE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDU5NDNEQUVBNzA4NEU2NzcKUldSMzVvUnc2dHBEV1FrdklIYktINWhRZ0V6T1RYZ0svQzRpM0dOSGxQN2hwRklOUGRJY3ZpTG4K";

// R-900 item 2: a build for disposable machines only. It takes the public half of a key that the
// test run made, in place of the release key, so it never admits a real release, and a release
// build (no debug assertions) refuses to compile with it.
#[cfg(all(feature = "test-release-key", not(debug_assertions)))]
compile_error!("the feature test-release-key is for debug builds on disposable machines only");

/// The key that this build trusts; `None` only when the constant does not read, which a test
/// refuses.
#[must_use]
pub fn trusted_key() -> Option<PublicKey> {
    #[cfg(feature = "test-release-key")]
    let text = env!("ANIMA_DAEMON_TEST_RELEASE_KEY");
    #[cfg(not(feature = "test-release-key"))]
    let text = RELEASE_KEY;
    PublicKey::from_key_file(text.trim()).ok()
}

/// The largest signature file that is read.
const MAX_SIGNATURE_BYTES: usize = 4 * 1024;

/// A release folder and the version that the operator asked for.
#[derive(Clone, Debug)]
pub struct ReleaseFolder {
    pub folder: PathBuf,
    pub version: Version,
}

/// Why the release was not taken: nothing is installed (ROL-011).
#[derive(Debug, thiserror::Error)]
pub enum ReleaseError {
    #[error("{} is missing or is not a plain file", .0.display())]
    Missing(PathBuf),
    #[error("the release was refused: {0}")]
    Refused(Refusal),
    #[error("the program could not be copied: {0}")]
    Copy(io::ErrorKind),
}

impl ReleaseFolder {
    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    fn read(&self, name: &str, limit: usize) -> Result<Vec<u8>, ReleaseError> {
        let path = self.file(name);
        files::read_plain(&path, limit).map_err(|_| ReleaseError::Missing(path))
    }

    /// The record of the asked version, checked with `key` for `target`.
    ///
    /// # Errors
    /// [`ReleaseError`] for a file that is missing or the first check that fails.
    pub fn verify(&self, key: &PublicKey, target: Target) -> Result<Checked, ReleaseError> {
        let record = self.read(RECORD_FILE, MAX_RECORD_BYTES)?;
        let signature = self.read(SIGNATURE_FILE, MAX_SIGNATURE_BYTES)?;
        let signature = String::from_utf8(signature)
            .map_err(|_| ReleaseError::Refused(Refusal::RecordSignature))?;
        let expected = Expected {
            version: self.version,
            target,
            program: Program::Daemon,
        };
        release_record::check(&record, &signature, key, expected).map_err(ReleaseError::Refused)
    }

    /// Copies the program of `checked` to a new file next to `target` (mode 0755) through the check
    /// of its size and SHA-256, and gives the file and its temporary path.
    ///
    /// # Errors
    /// `Refused(FileMismatch)` for bytes that are not those of the record; `Copy` for a failed write.
    pub fn stage(
        &self,
        checked: &Checked,
        target: &Path,
    ) -> Result<(std::fs::File, PathBuf), ReleaseError> {
        let path = self.file(&checked.file.name);
        let from = files::open_plain(&path, checked.file.size)
            .map_err(|_| ReleaseError::Refused(Refusal::FileMismatch))?;
        let copy = |error: io::Error| ReleaseError::Copy(error.kind());
        let (mut to, temporary) = files::create_next(target, 0o755).map_err(copy)?;
        let mut check = FileCheck::new(&checked.file);
        let mut from = from.take(checked.file.size.saturating_add(1));
        let mut chunk = vec![0; 64 * 1024];
        loop {
            let read = from.read(&mut chunk).map_err(copy)?;
            if read == 0 {
                break;
            }
            check
                .update(&chunk[..read])
                .map_err(ReleaseError::Refused)?;
            to.write_all(&chunk[..read]).map_err(copy)?;
        }
        check.finish().map_err(ReleaseError::Refused)?;
        Ok((to, temporary))
    }
}
