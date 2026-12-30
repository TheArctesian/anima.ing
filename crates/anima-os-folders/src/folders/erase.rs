//! Erasing a removed folder, after its name was typed or its days in Removed are over.
use super::{Folders, files::tree, nested};
use crate::{Error, Result, budget::Budget, retention, volumes::Volumes};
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
        // A person confirmed an erase that began.
        if removed.is_some_and(|removed| removed.is_over() || removed.erase_began) {
            self.erase(id)?;
        }
        Ok(())
    }

    /// Go on with the erases that began. The first one that needs more time ends this, so that the
    /// start of the server does not wait for all.
    pub fn finish_erases(&mut self) {
        let began = self.record.folders.iter();
        let began = began.filter(|folder| folder.erase_began());
        for id in began.map(|folder| folder.id).collect::<Vec<_>>() {
            match self.erase(id) {
                Ok(()) => (),
                Err(Error::Unfinished) => return,
                Err(error) => eprintln!("anima-os-folders: folder {id}: {error}"),
            }
        }
    }

    /// The restore points go last, so a refusal on the way loses none. The folder stays in the
    /// record until all is gone, so that the same request goes on after a stop.
    pub(super) fn erase(&mut self, id: Uuid) -> Result<()> {
        if self.has_strangers(self.record.folder(id)?)? {
            return Err(Error::InUse(
                "The folder holds something that Anima did not make. Run the folder check.",
            ));
        }
        self.change(|record| {
            let removed = &mut record.folder_mut(id)?.removed;
            removed.get_or_insert_default().erase_began = true;
            Ok(())
        })?;
        let folder = self.record.folder(id)?;
        let (files, apart) = (self.files(id), self.directory(id).join(nested::NESTED));
        let budget = Budget::new(self.erase_time);
        match nested::take_apart(&self.volumes, &files, &apart, budget.half()) {
            // The search loses nothing, but in a very large folder it could take the whole time
            // of each request. What is erased one by one does not come back.
            Err(Error::Unfinished) => {
                self.empty_if_there(&files, budget)?;
                self.empty_if_there(&apart, budget)?;
            }
            taken => taken?,
        }
        let points = folder.points.iter();
        let points = points.map(|point| self.point_path(id, point.id));
        for volume in std::iter::once(files).chain(points) {
            if volume.try_exists()? {
                self.volumes.delete(&volume)?;
                budget.check()?;
            }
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

    fn empty_if_there(&self, directory: &Path, budget: Budget) -> Result<()> {
        if !directory.try_exists()? {
            return Ok(());
        }
        // Only root can change the path to it.
        let top = fs::File::open(directory)?.into();
        tree::empty(&self.volumes, &top, budget)
    }

    pub(super) fn delete_if_there(&self, volume: &Path) -> Result<()> {
        if volume.try_exists()? {
            self.volumes.delete(volume)?;
        }
        Ok(())
    }
}
