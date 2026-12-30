//! The folders of this server: the record and the drive, changed together.
//!
//! A change that adds writes the record first. One that erases writes it last, after the drive
//! has committed the erase. So after a power loss each subvolume of ours is in the record, and an unknown one is never ours to delete.
mod differences;
mod erase;
mod files;
mod held;
mod nested;
mod points;
mod room;
mod saved;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trial;

pub use files::Shown;

use crate::{
    Error, Result,
    budget::ERASE_TIME,
    record::{Folder, Record, Removed, Right, Who, notes::Notes},
    reserve::Space,
    volumes::Volumes,
};
use nested::NESTED;
use std::{
    fs,
    io::ErrorKind::{DirectoryNotEmpty, NotFound},
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

const MINIMUM_LIMIT: u64 = 1 << 30;
/// Beside the record.
const NOTES: &str = "daily.json";
const FULL: &str = "The drive has too little free space above the part that the server keeps.";

pub struct Folders<V> {
    root: PathBuf,
    record_path: PathBuf,
    record: Record,
    notes: Notes,
    notes_path: PathBuf,
    /// The drive had no space for the last record, so it still names points that are gone.
    unsaved: bool,
    volumes: V,
    /// For one request.
    erase_time: Duration,
}

/// A restore point of a folder.
#[derive(Clone, Copy)]
pub struct PointOf {
    pub folder: Uuid,
    pub point: Uuid,
}

/// The request that makes a folder, and its time when that is known.
#[derive(Clone, Copy)]
pub struct By {
    pub request_id: Option<Uuid>,
    pub now: Option<u64>,
}

impl From<Option<u64>> for By {
    fn from(now: Option<u64>) -> Self {
        Self {
            request_id: None,
            now,
        }
    }
}

struct Wanted {
    name: String,
    limit_bytes: u64,
    by: By,
}

/// Where the files of a new folder come from.
enum Origin<'a> {
    Empty,
    Point(&'a Path),
}

impl<V: Volumes> Folders<V> {
    pub fn open(root: &Path, record_path: &Path, volumes: V) -> Result<Self> {
        let notes_path = record_path.with_file_name(NOTES);
        Ok(Self {
            root: root.into(),
            record_path: record_path.into(),
            record: Record::load(record_path)?,
            notes: Notes::load(&notes_path),
            notes_path,
            unsaved: false,
            volumes,
            erase_time: ERASE_TIME,
        })
    }

    pub fn record(&self) -> &Record {
        &self.record
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    pub fn space(&self) -> Result<Space> {
        self.volumes.space()
    }

    pub fn files(&self, id: Uuid) -> PathBuf {
        self.directory(id).join("data")
    }

    pub fn used(&self, id: Uuid) -> Option<u64> {
        self.volumes.used(&self.files(id))
    }

    pub fn create(&mut self, name: String, limit_bytes: u64, by: impl Into<By>) -> Result<Uuid> {
        let by = by.into();
        if let Some(made) = self.made_before(by) {
            return made;
        }
        let wanted = Wanted {
            name,
            limit_bytes,
            by,
        };
        self.build(wanted, &Origin::Empty)
    }

    pub fn rename(&mut self, id: Uuid, name: String) -> Result<()> {
        self.record.active(id)?;
        self.record.require_free_name(&name, id)?;
        self.change(|record| {
            record.folder_mut(id)?.name = name;
            Ok(())
        })
    }

    pub fn set_limit(&mut self, id: Uuid, limit_bytes: u64) -> Result<()> {
        let old = self.record.active(id)?.limit_bytes;
        self.require_files(id)?;
        require_limit(limit_bytes)?;
        let used = self.used(id);
        if used.is_some_and(|used| used > limit_bytes) {
            return Err(Error::LimitBelowUse);
        }
        if limit_bytes > old {
            self.require_room(limit_bytes - old)?;
        }
        self.change(|record| {
            record.folder_mut(id)?.limit_bytes = limit_bytes;
            Ok(())
        })?;
        self.volumes.limit(&self.files(id), limit_bytes)
    }

    pub fn set_access(&mut self, id: Uuid, who: Who, right: Option<Right>) -> Result<()> {
        self.change(|record| record.set_access(id, who, right))
    }

    /// Hide the folder. Its files stay for 30 days.
    pub fn remove(&mut self, id: Uuid, typed: &str, now: Option<u64>) -> Result<()> {
        let folder = self.record.active(id)?;
        folder.confirm(typed)?;
        if folder.has_apps() {
            return Err(Error::InUse(
                "An application uses the folder. Take its access away first.",
            ));
        }
        self.change(|record| {
            let at = now;
            record.folder_mut(id)?.removed = Some(Removed {
                at,
                ..Removed::default()
            });
            Ok(())
        })?;
        // A power loss while the folder was made can leave it only in the record.
        let directory = self.directory(id);
        if directory.try_exists()? {
            self.volumes.enclose(&directory, false)?;
        }
        Ok(())
    }

    pub fn undelete(&mut self, id: Uuid) -> Result<()> {
        let folder = self.record.removed(id)?;
        if folder.erase_began() {
            return Err(Error::EraseBegan);
        }
        self.require_files(id)?;
        self.record.require_free_name(&folder.name, id)?;
        self.require_room(folder.promised(self.used(id)))?;
        self.change(|record| {
            record.folder_mut(id)?.removed = None;
            Ok(())
        })?;
        self.volumes.enclose(&self.directory(id), true)
    }

    fn directory(&self, id: Uuid) -> PathBuf {
        self.root.join(id.to_string())
    }

    /// Save the changed record before it counts.
    fn change(&mut self, edit: impl FnOnce(&mut Record) -> Result<()>) -> Result<()> {
        let mut next = self.record.clone();
        edit(&mut next)?;
        self.save(&next)?;
        self.record = next;
        Ok(())
    }

    /// What an earlier request with the same identifier made.
    fn made_before(&self, by: By) -> Option<Result<Uuid>> {
        let request = by.request_id?;
        let mut folders = self.record.folders.iter();
        let made =
            folders.find(|folder| folder.request_id == Some(request) && !folder.erase_began())?;
        Some(self.require_files(made.id).map(|()| made.id))
    }

    fn build(&mut self, wanted: Wanted, origin: &Origin<'_>) -> Result<Uuid> {
        require_limit(wanted.limit_bytes)?;
        self.require_room(wanted.limit_bytes)?;
        let id = Uuid::now_v7();
        self.change(|record| {
            record.add(Folder {
                id,
                name: wanted.name,
                limit_bytes: wanted.limit_bytes,
                created_at: wanted.by.now,
                request_id: wanted.by.request_id,
                removed: None,
                shares_bytes: matches!(origin, Origin::Point(_)),
                access: Vec::new(),
                points: Vec::new(),
            })
        })?;
        if let Err(error) = self.lay_out(id, origin) {
            // When this fails too, the folder is in Removed, and its erase goes on later.
            self.erase(id)?;
            return Err(error);
        }
        Ok(id)
    }

    fn lay_out(&self, id: Uuid, origin: &Origin<'_>) -> Result<()> {
        fs::create_dir(self.directory(id))?;
        let files = self.files(id);
        match origin {
            Origin::Empty => self.volumes.create(&files)?,
            Origin::Point(point) => self.copy_point(id, point)?,
        }
        self.settle_one(self.record.folder(id)?)
    }

    fn settle_one(&self, folder: &Folder) -> Result<()> {
        match fs::remove_dir(self.directory(folder.id).join(NESTED)) {
            // With volumes in it, an erase of the folder did not end. The next one goes on.
            Err(error) if ![NotFound, DirectoryNotEmpty].contains(&error.kind()) => {
                return Err(error.into());
            }
            _ => (),
        }
        let files = self.files(folder.id);
        self.volumes.limit(&files, folder.limit_bytes)?;
        self.volumes.share(&files)?;
        let open = folder.removed.is_none();
        self.volumes.enclose(&self.directory(folder.id), open)
    }

    fn require_files(&self, id: Uuid) -> Result<()> {
        if self.files(id).try_exists()? {
            Ok(())
        } else {
            Err(Error::Missing)
        }
    }

    /// Refuse a promise that the drive cannot keep when every folder fills up.
    fn require_room(&self, bytes: u64) -> Result<()> {
        let active = |folder: &&Folder| folder.removed.is_none();
        let promised = self.record.folders.iter().filter(active);
        let promised = promised.map(|folder| folder.promised(self.used(folder.id)));
        if !self
            .volumes
            .space()?
            .keeps(promised.fold(bytes, u64::saturating_add))
        {
            return Err(Error::NoSpace(FULL));
        }
        Ok(())
    }
}

fn require_limit(bytes: u64) -> Result<()> {
    if bytes < MINIMUM_LIMIT {
        return Err(Error::BadRequest("Choose a limit of at least 1 GiB."));
    }
    Ok(())
}
