use super::Folders;
use crate::{
    record::{Record, notes::Notes},
    volumes::Volumes,
};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// What the server knows of all folders after one whole change. What the drive counts is not here,
/// because each reader asks the drive for it.
#[derive(Clone)]
pub struct Facts {
    root: PathBuf,
    pub record: Record,
    pub notes: Notes,
}

impl Facts {
    pub fn files(&self, id: Uuid) -> PathBuf {
        files(&self.root, id)
    }
}

impl<V: Volumes> Folders<V> {
    pub fn facts(&self) -> Facts {
        Facts {
            root: self.root.clone(),
            record: self.record.clone(),
            notes: self.notes.clone(),
        }
    }
}

pub(super) fn files(root: &Path, id: Uuid) -> PathBuf {
    root.join(id.to_string()).join("data")
}
