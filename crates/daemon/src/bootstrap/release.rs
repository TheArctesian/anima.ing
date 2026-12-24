//! The release that the bootstrap installs: the record, its signature and the program, from a
//! folder with the layout of the release host (`<target>/<version>/`, ROL-005). The check is that
//! of ROL-010, by this program with the key that it holds, in its order: the signature of the
//! record, then its version, target and program, then the size and the SHA-256 of the file as its
//! bytes are copied. The copy is what is installed, so a later change of the folder has no effect.

pub mod account;
pub mod fetch;
pub mod fetched;

use std::io;
use std::path::{Path, PathBuf};

use release_record::{
    Checked, Expected, MAX_RECORD_BYTES, Program, RECORD_FILE, Refusal, SIGNATURE_FILE, Target,
    Version,
};

use super::files;
use crate::update::{CopyError, ReleaseKeys, copy_checked, is_nightly};

/// The largest signature file that is read.
const MAX_SIGNATURE_BYTES: usize = 4 * 1024;

/// The file of a fetched release folder that holds what the legacy program printed for
/// `--version`, written by the account of the daemon (U11 final pass, B3).
pub const LEGACY_VERSION_FILE: &str = "legacy-version";

/// The most bytes of that output that are kept and read: `anima-daemon ` and three parts of 9
/// digits, with an end of line, take 43.
pub const MAX_LEGACY_VERSION_BYTES: usize = 64;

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
    #[error(
        "the release is lower than this program: the bootstrap never installs a version lower than its own (ROL-012)"
    )]
    Lower,
    #[error(
        "the release is of the other channel than this program (stable or nightly): the bootstrap never changes the channel"
    )]
    Channel,
    #[error(
        "the release is lower than the legacy daemon {0} that runs on this machine: the bootstrap never installs a version lower than the one that runs (ROL-012)"
    )]
    LowerThanLegacy(Version),
}

/// The version of this program: that of its release, or that of the crate in a build that is not
/// a release (a test).
#[must_use]
pub fn own_version() -> Option<Version> {
    crate::update::own_version().or_else(|| env!("CARGO_PKG_VERSION").parse().ok())
}

/// Whether the bootstrap that runs as `own` may install `release`, signed with the nightly key or
/// not (S2 of the U28 review), on a machine whose legacy daemon is `legacy` when it is known. R-900
/// item 1 lets the second unit take a record of either key, as the hub chooses the channel; the
/// bootstrap has no hub to choose, so it keeps the channel of its own program and never goes lower
/// than its own version or than the legacy daemon (ROL-012; U11 final pass, B3). A nightly is
/// `0.0.N` today (the section "The version of a nightly" of the plan); task U17 changes that form,
/// and this rule with it.
///
/// # Errors
/// [`ReleaseError::Lower`], [`ReleaseError::LowerThanLegacy`] or [`ReleaseError::Channel`].
pub fn admits(
    release: Version,
    signed_by_nightly: bool,
    own: Version,
    legacy: Option<Version>,
) -> Result<(), ReleaseError> {
    let first_stable: Version = "0.1.0".parse().map_err(|_| ReleaseError::Lower)?;
    if release < own {
        return Err(ReleaseError::Lower);
    }
    if let Some(legacy) = legacy
        && release < legacy
    {
        return Err(ReleaseError::LowerThanLegacy(legacy));
    }
    if signed_by_nightly != (own < first_stable) {
        return Err(ReleaseError::Channel);
    }
    Ok(())
}

/// The version in what `anima-daemon --version` prints (`crates/daemon/src/cli.rs`):
/// `anima-daemon MAJOR.MINOR.PATCH` and an end of line, with the rule of BLD-002. `None` for each
/// other text, which the bootstrap takes as an unknown version.
#[must_use]
pub fn legacy_version_of(printed: &[u8]) -> Option<Version> {
    let text = std::str::from_utf8(printed).ok()?;
    let line = text.strip_suffix('\n').unwrap_or(text);
    line.strip_prefix("anima-daemon ")?.parse().ok()
}

impl ReleaseFolder {
    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    fn read(&self, name: &str, limit: usize) -> Result<Vec<u8>, ReleaseError> {
        let path = self.file(name);
        files::read_plain(&path, limit).map_err(|_| ReleaseError::Missing(path))
    }

    /// The version of the legacy daemon that the account wrote into this folder; `None` when it
    /// is not there, is not a plain file of the folder's owner, or is not the line that
    /// `anima-daemon --version` prints.
    #[must_use]
    pub fn legacy_version(&self) -> Option<Version> {
        let bytes = files::read_plain(&self.file(LEGACY_VERSION_FILE), MAX_LEGACY_VERSION_BYTES);
        legacy_version_of(&bytes.ok()?)
    }

    /// The record of the asked version, checked with `keys` for `target`, then by [`admits`] with
    /// the version of the legacy daemon when it is known.
    ///
    /// # Errors
    /// [`ReleaseError`] for a file that is missing or the first check that fails.
    pub fn verify(
        &self,
        keys: &ReleaseKeys,
        target: Target,
        legacy: Option<Version>,
    ) -> Result<Checked, ReleaseError> {
        let record = self.read(RECORD_FILE, MAX_RECORD_BYTES)?;
        let signature = self.read(SIGNATURE_FILE, MAX_SIGNATURE_BYTES)?;
        let signature = String::from_utf8(signature)
            .map_err(|_| ReleaseError::Refused(Refusal::RecordSignature))?;
        let expected = Expected {
            version: self.version,
            target,
            program: Program::Daemon,
        };
        let (checked, signer) = keys
            .check_signed(&record, &signature, expected)
            .map_err(ReleaseError::Refused)?;
        let own = own_version().ok_or(ReleaseError::Lower)?;
        admits(checked.record.version, is_nightly(&signer), own, legacy)?;
        Ok(checked)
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
        copy_checked(from, &mut to, &checked.file).map_err(|error| match error {
            CopyError::Refused(refusal) => ReleaseError::Refused(refusal),
            CopyError::Io(kind) => ReleaseError::Copy(kind),
        })?;
        Ok((to, temporary))
    }
}
