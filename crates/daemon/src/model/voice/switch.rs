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

/// `None` with no file, which means off.
///
/// # Errors
/// [`SetError`] for a file that is not the private file of this user, or that the contract does not permit.
pub fn read(dir: &Path) -> Result<Option<Set>, SetError> {
    use std::os::unix::fs::MetadataExt as _;
    let path = dir.join(FILE);
    let Some(bytes) = private_file::read_within(&path, MAX_BYTES)? else {
        return Ok(None);
    };
    let switch = Switch::read(&bytes).ok_or(SetError::Unreadable)?;
    let meta = std::fs::symlink_metadata(&path).map_err(PrivateFileError::Io)?;
    let stamp = format!("{}-{}-{}", meta.ino(), meta.mtime(), meta.mtime_nsec());
    Ok(Some(Set { switch, stamp }))
}

/// # Errors
/// [`PrivateFileError`] when the file cannot be written; the old file then stays.
pub fn write(dir: &Path, switch: &Switch) -> Result<(), PrivateFileError> {
    let text = serde_json::to_vec(switch).map_err(std::io::Error::other)?;
    private_file::write(dir, FILE, &text)
}
