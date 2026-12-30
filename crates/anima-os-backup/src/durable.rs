//! Private files that a reader sees with the old or the new contents, also after a power loss.
use std::{
    fs::{self, DirBuilder, File},
    io::{self, Write as _},
    os::unix::fs::DirBuilderExt as _,
    path::Path,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::failure::{Failure, Reason};

pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    File::open(folder)?.sync_all()
}

/// Reads a record. An absent one is a new server. A damaged one, or one of a newer program, is an
/// error: to treat it as empty would hide that copies failed.
pub(crate) fn read<T: Default + DeserializeOwned>(path: &Path) -> Result<T, Failure> {
    const DAMAGED: Failure = Failure::new(Reason::NeedsPerson, "The backup record cannot be read.");
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| DAMAGED),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(_) => Err(DAMAGED),
    }
}

pub(crate) fn write(path: &Path, record: &impl Serialize) -> Result<(), Failure> {
    serde_json::to_vec(record)
        .map_err(io::Error::from)
        .and_then(|bytes| replace(path, &bytes))
        .map_err(|_| Failure::internal("The backup record could not be written."))
}

/// Makes a private folder and those above it, when they are absent.
pub(crate) fn folder(path: &Path) -> Result<(), Failure> {
    DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(path)
        .map_err(|_| Failure::internal("A folder of the backup program could not be made."))
}

/// The version of a record. This program reads no other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub(crate) struct Version;

impl TryFrom<u32> for Version {
    type Error = &'static str;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        (version == 1)
            .then_some(Self)
            .ok_or("A different version of the program wrote this.")
    }
}

impl From<Version> for u32 {
    fn from(_: Version) -> Self {
        1
    }
}

/// Makes the removal of a file survive a power loss.
pub(crate) fn settle(removed: &Path) -> Result<(), Failure> {
    let above = removed.parent().filter(|above| above.exists());
    above
        .map_or(Ok(()), |above| File::open(above)?.sync_all())
        .map_err(|_| Failure::internal("The drive of the system could not be written."))
}
