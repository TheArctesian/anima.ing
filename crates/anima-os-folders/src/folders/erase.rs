//! Erasing a removed folder, after its name was typed or its days in Removed are over.
use super::{Folders, nested};
use crate::{Error, Result, retention, volumes::Volumes};
use std::{fs, path::Path};
use uuid::Uuid;

impl<V: Volumes> Folders<V> {
    /// Erase a removed folder and its restore points now.
    pub fn purge(&mut self, id: Uuid, typed: &str) -> Result<()> {
        self.record.removed(id)?.confirm(typed)?;
        self.erase(id)
    }

    /// Count this day for a removed folder, and erase the folder when its days are over.
    pub fn count_day(&mut self, id: Uuid, now: u64) -> Result<()> {
        self.change(|record| {
            if let Some(removed) = &mut record.folder_mut(id)?.removed {
                removed.count(retention::day(now));
            }
            Ok(())
        })?;
        let removed = self.record.removed(id)?.removed.as_ref();
        if removed.is_some_and(crate::record::Removed::is_over) {
            self.erase(id)?;
        }
        Ok(())
    }

    /// The restore points go last, so a refusal on the way loses none.
    pub(super) fn erase(&mut self, id: Uuid) -> Result<()> {
        let folder = self.record.folder(id)?;
        if self.has_strangers(folder)? {
            return Err(Error::InUse(
                "The folder holds something that Anima did not make. Run the folder check.",
            ));
        }
        let (files, apart) = (self.files(id), self.directory(id).join(nested::NESTED));
        nested::take_apart(&self.volumes, &files, &apart)?;
        self.delete_if_there(&files)?;
        for point in &folder.points {
            self.delete_if_there(&self.point_path(id, point.id))?;
        }
        for directory in [apart, self.points_directory(id), self.directory(id)] {
            // Not a recursive removal: something that we did not make stops it here.
            if directory.try_exists()? {
                fs::remove_dir(directory)?;
            }
        }
        self.volumes.commit()?;
        self.change(|record| {
            record.folders.retain(|folder| folder.id != id);
            Ok(())
        })
    }

    pub(super) fn delete_if_there(&self, volume: &Path) -> Result<()> {
        if volume.try_exists()? {
            self.volumes.delete(volume)?;
        }
        Ok(())
    }
}
