use super::Folders;
use crate::{
    record::{Record, notes::Notes},
    volumes::Volumes,
};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// What the server tells of all folders after one whole change. What the drive counts is not here,
/// because each reader asks the drive for it.
#[derive(Clone)]
pub struct Facts {
    root: PathBuf,
    /// Without the point that is deleted and whose delete is not written yet.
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
        let mut record = self.record.clone();
        for folder in &mut record.folders {
            folder.points.retain(|point| !self.is_deleted(point.id));
        }
        Facts {
            root: self.root.clone(),
            record,
            notes: self.notes.clone(),
        }
    }

    /// Whether the server deleted this point for its space, and the record still names it until the
    /// delete is written. A delete that failed, or that a power loss undid, leaves the point.
    pub(super) fn is_deleted(&self, point: Uuid) -> bool {
        let going = self.notes.room.removing.as_ref();
        going.is_some_and(|gone| {
            let path = self.point_path(gone.folder, gone.point);
            gone.point == point && !path.try_exists().unwrap_or(true)
        })
    }
}

pub(super) fn files(root: &Path, id: Uuid) -> PathBuf {
    root.join(id.to_string()).join("data")
}
