//! Writing the record on a drive that can be full.
//!
//! The server makes room by removing points, and it must write that down. A small file holds some
//! space for this, and goes when the record cannot be written. A later look at the drive makes it
//! again.
use super::Folders;
use crate::{Result, record::Record, reserve::Space, volumes::Volumes};
use rustix::fs::{FallocateFlags, fallocate};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Beside the record.
pub(super) const SPARE: &str = "spare";
/// Some writes of the record, whose old versions the drive gives back only later.
const SPARE_BYTES: u64 = 16 << 20;

impl<V: Volumes> Folders<V> {
    pub(super) fn save(&mut self, record: &Record) -> Result<()> {
        if let Err(error) = record.save(&self.record_path) {
            // With no such file there is nothing more to give.
            if fs::remove_file(self.spare_path()).is_err() {
                return Err(error);
            }
            eprintln!("anima-os-folders: the record needs the spare space: {error}");
            self.volumes.commit()?;
            record.save(&self.record_path)?;
        }
        self.unsaved = false;
        Ok(())
    }

    /// Take points out of the record that are gone from the drive. That is a fact also when it cannot
    /// be written now: a refusal would keep the drive full for ever.
    pub(super) fn forget_points(&mut self, gone: &[Uuid]) {
        for folder in &mut self.record.folders {
            folder.points.retain(|point| !gone.contains(&point.id));
        }
        self.unsaved = true;
        self.save_present();
    }

    /// Write what could not be written before, and hold the spare space again when enough is free.
    pub(super) fn heal(&mut self, space: Space) {
        if self.unsaved {
            self.save_present();
        }
        if space.missing() == 0
            && let Err(error) = hold(&self.spare_path())
        {
            eprintln!("anima-os-folders: the spare space for the record: {error}");
        }
    }

    fn save_present(&mut self) {
        let record = self.record.clone();
        if let Err(error) = self.save(&record) {
            eprintln!("anima-os-folders: the record is saved later: {error}");
        }
    }

    fn spare_path(&self) -> PathBuf {
        self.record_path.with_file_name(SPARE)
    }
}

fn hold(path: &Path) -> Result<()> {
    if fs::metadata(path).is_ok_and(|there| there.len() == SPARE_BYTES) {
        return Ok(());
    }
    let held = fallocate(File::create(path)?, FallocateFlags::empty(), 0, SPARE_BYTES);
    Ok(held.map_err(std::io::Error::from)?)
}
