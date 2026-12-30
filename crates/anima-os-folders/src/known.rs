//! What the other programs of this server may know of the folders, straight from the record.
//!
//! The program that shares folders reads it while the folder broker waits for it, so it cannot ask
//! the broker.
use crate::{Result, record::Record};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const ROOT: &str = "/persist/folders";
pub const RECORD: &str = "/persist/anima-folders/folders.json";
/// Where `anima-os-sharing` takes requests.
pub const SHARING_SOCKET: &str = "/run/anima-sharing/broker.sock";
/// The unit that has the shares open.
pub const SAMBA: &str = "anima-samba.service";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub id: Uuid,
    pub name: String,
    /// The directory with the files. Restore points are beside it, never in it.
    pub files: PathBuf,
    /// The folder is in Removed, or its erase began.
    pub removed: bool,
}

/// # Errors
/// The record is damaged. One that does not exist is a server with no folders.
pub fn read(record: &Path, root: &Path) -> Result<Vec<Known>> {
    Ok(all(&Record::load(record)?, root))
}

pub(crate) fn all(record: &Record, root: &Path) -> Vec<Known> {
    let folders = record.folders.iter().map(|folder| Known {
        id: folder.id,
        name: folder.name.clone(),
        files: files(root, folder.id),
        removed: folder.removed.is_some(),
    });
    folders.collect()
}

pub(crate) fn files(root: &Path, id: Uuid) -> PathBuf {
    root.join(id.to_string()).join("data")
}
