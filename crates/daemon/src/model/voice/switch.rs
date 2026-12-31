//! The switch of the voice models at the machine: the file `voice-models` in the daemon folder (Section 2).

use std::path::Path;

use daemon_core::model_work::voice::switch::{FILE, MAX_BYTES, Switch};

use crate::config::private_file::{self, PrivateFileError};

/// The switch as a person left it. `stamp` changes each time a person writes it, also with the same words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    pub switch: Switch,
    pub stamp: String,
}

#[derive(Debug, thiserror::Error)]
pub enum SetError {
    #[error("{0}")]
    File(#[from] PrivateFileError),
    #[error("the file of the voice models does not read")]
    Unreadable,
}

/// Written when a person asks for a stopped model again. Only its stamp counts, so it holds nothing.
const AGAIN: &str = "voice-models-again";

fn stamp(path: &Path) -> std::io::Result<String> {
    use std::os::unix::fs::MetadataExt as _;
    let meta = std::fs::symlink_metadata(path)?;
    Ok(format!(
        "{}-{}-{}",
        meta.ino(),
        meta.mtime(),
        meta.mtime_nsec()
    ))
}

/// `None` with no file, which means off.
///
/// # Errors
/// [`SetError`] for a file that is not the private file of this user, or that the contract does not permit.
pub fn read(dir: &Path) -> Result<Option<Set>, SetError> {
    let path = dir.join(FILE);
    let Some(bytes) = private_file::read_within(&path, MAX_BYTES)? else {
        return Ok(None);
    };
    let switch = Switch::read(&bytes).ok_or(SetError::Unreadable)?;
    let stamp = stamp(&path).map_err(PrivateFileError::Io)?;
    Ok(Some(Set { switch, stamp }))
}

/// # Errors
/// [`PrivateFileError`] when the file cannot be written; the old file then stays.
pub fn write(dir: &Path, switch: &Switch) -> Result<(), PrivateFileError> {
    let text = serde_json::to_vec(switch).map_err(std::io::Error::other)?;
    private_file::write(dir, FILE, &text)
}

/// The last time that a person asked for a stopped model again; `None` when nobody did.
pub(super) fn asked_again(dir: &Path) -> Option<String> {
    stamp(&dir.join(AGAIN)).ok()
}

/// # Errors
/// [`PrivateFileError`] when the file cannot be written.
pub(super) fn ask_again(dir: &Path) -> Result<(), PrivateFileError> {
    private_file::write(dir, AGAIN, &[])
}
