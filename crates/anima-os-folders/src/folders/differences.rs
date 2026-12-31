//! What a power loss or a person at the command line left different between the record and the
//! drive. It is reported and never repaired by deleting.
use super::{Folders, nested::NESTED};
use crate::{Error, Result, record::Folder, volumes::Volumes};
use serde::Serialize;
use std::{collections::HashSet, fs, io, path::Path};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Difference {
    /// In the record, with no files on the drive.
    MissingFiles {
        folder: Uuid,
    },
    MissingPoint {
        folder: Uuid,
        point: Uuid,
    },
    /// On the drive, and not in the record.
    UnknownFolder {
        name: String,
    },
    UnknownEntry {
        folder: Uuid,
        name: String,
    },
    /// An application or a person made a Btrfs volume in the folder. The limit does not count it
    /// and restore points leave it out.
    NestedVolumes {
        folder: Uuid,
    },
    /// The limit or the access of the folder could not be set again.
    NotSettled {
        folder: Uuid,
    },
    /// The drive did not say what is there. With no folder, that is the list of all folders or
    /// the count of what each one holds.
    NotRead {
        folder: Option<Uuid>,
    },
    /// The drive counts wrong, so no limit is reliable until a person starts
    /// `btrfs quota rescan`. That can slow the server for hours.
    WrongCounts {},
}

impl<V: Volumes> Folders<V> {
    /// Set the limit and the access of each folder again, because a stop can fall between the
    /// steps of a change. A folder that fails holds back no other one.
    pub fn settle(&self) -> Vec<Difference> {
        let mut found = Vec::new();
        for folder in &self.record.folders {
            let there = self.files(folder.id).try_exists();
            let settled = there.map_err(Error::from).and_then(|there| {
                let settled = there.then(|| self.settle_one(folder));
                settled.unwrap_or(Ok(()))
            });
            if let Err(error) = settled {
                eprintln!("anima-os-folders: folder {}: {error}", folder.id);
                found.push(Difference::NotSettled { folder: folder.id });
            }
        }
        found
    }

    pub fn differences(&self) -> Vec<Difference> {
        let mut found = or_not_read(None, self.unknown_folders());
        for folder in &self.record.folders {
            found.extend(or_not_read(
                Some(folder.id),
                self.folder_differences(folder),
            ));
        }
        let counts = self.volumes.counts_right();
        let wrong = counts.map(|right| (!right).then_some(Difference::WrongCounts {}));
        found.extend(or_not_read(None, wrong.map(Vec::from_iter)));
        found
    }

    fn unknown_folders(&self) -> Result<Vec<Difference>> {
        let known = self.record.folders.iter();
        let known: HashSet<_> = known.map(|folder| folder.id.to_string()).collect();
        let unknown = names(&self.root)?.into_iter();
        Ok(unknown
            .filter(|name| !known.contains(name))
            .map(|name| Difference::UnknownFolder { name })
            .collect())
    }

    /// The entries in the directory of a folder that no change of ours made.
    fn strangers(&self, folder: &Folder) -> Result<Vec<String>> {
        let points: HashSet<_> = folder
            .points
            .iter()
            .map(|point| point.id.to_string())
            .collect();
        let mut found = names(&self.directory(folder.id))?;
        found.retain(|name| !["data", "points", NESTED].contains(&name.as_str()));
        let there = names(&self.points_directory(folder.id))?.into_iter();
        found.extend(there.filter(|name| !points.contains(name)));
        Ok(found)
    }

    pub(super) fn has_strangers(&self, folder: &Folder) -> Result<bool> {
        Ok(!self.strangers(folder)?.is_empty())
    }

    fn folder_differences(&self, folder: &Folder) -> Result<Vec<Difference>> {
        let id = folder.id;
        let mut found = Vec::new();
        if !self.files(id).try_exists()? {
            found.push(Difference::MissingFiles { folder: id });
        }
        // An erase that stopped leaves the volumes that it moved out of the files.
        let moved = self.directory(id).join(NESTED).try_exists()?;
        if moved || (self.files(id).try_exists()? && self.volumes.nested(&self.files(id))?) {
            found.push(Difference::NestedVolumes { folder: id });
        }
        for point in &folder.points {
            if !self.point_path(id, point.id).try_exists()? && !self.is_deleted(point.id) {
                let point = point.id;
                found.push(Difference::MissingPoint { folder: id, point });
            }
        }
        let strangers = self.strangers(folder)?.into_iter();
        found.extend(strangers.map(|name| Difference::UnknownEntry { folder: id, name }));
        Ok(found)
    }
}

fn or_not_read(folder: Option<Uuid>, found: Result<Vec<Difference>>) -> Vec<Difference> {
    found.unwrap_or_else(|error| {
        eprintln!("anima-os-folders: folder {folder:?}: {error}");
        vec![Difference::NotRead { folder }]
    })
}

fn names(directory: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let name =
        |entry: io::Result<fs::DirEntry>| Ok(entry?.file_name().to_string_lossy().into_owned());
    entries.map(name).collect()
}
