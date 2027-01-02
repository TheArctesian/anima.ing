//! Restore points: read-only copies on the same drive, so they are not a backup.
use super::{
    By, FULL, Folders, Origin, PointOf, Wanted,
    files::{partial, tree::fresh_name},
    nested::{self, NESTED},
};
use crate::{
    Error, Result,
    record::{Point, PointKind},
    retention,
    volumes::{Place, Snapshot, Volumes},
};
use std::{
    ffi::OsStr,
    fs::{self, File},
    os::{fd::AsFd as _, unix::ffi::OsStrExt as _},
    path::{Path, PathBuf},
};
use uuid::Uuid;

const MAX_MANUAL: usize = 20;
/// The units that make the points of copies.
const BACKUP: &str = "anima-backup*.service";
/// Counted from the first day that saw the point.
const DAYS_OF_A_COPY: u32 = 7;

impl<V: Volumes> Folders<V> {
    pub fn add_point(&mut self, id: Uuid, kind: PointKind, now: Option<u64>) -> Result<Uuid> {
        let folder = self.record.active(id)?;
        self.require_files(id)?;
        let manual = |point: &&Point| point.kind == PointKind::Manual;
        if kind == PointKind::Manual && folder.points.iter().filter(manual).count() >= MAX_MANUAL {
            return Err(Error::TooMany(
                "The folder has 20 restore points of yours. Remove one first.",
            ));
        }
        // With a point of a person the folder can ask its whole limit again, whatever it holds
        // now. A daily point goes when space is low, so it takes no room from other folders.
        if kind == PointKind::Manual {
            let more = folder.limit_bytes - folder.promised(self.used(id));
            self.require_room(more)?;
        }
        let point = Uuid::now_v7();
        self.make_point(PointOf { folder: id, point }, kind, now)?;
        Ok(point)
    }

    /// Whether the point holds every file. It needs only the part that the server keeps, because
    /// the copy ends when space is low.
    pub fn add_temporary_point(&mut self, new: PointOf, now: Option<u64>) -> Result<bool> {
        let folder = self.record.active(new.folder)?;
        self.require_files(new.folder)?;
        if folder.point(new.point).is_ok() {
            return Err(Error::BadRequest("This restore point exists already."));
        }
        if !self.volumes.space()?.keeps(0) {
            return Err(Error::NoSpace(FULL));
        }
        self.make_point(new, PointKind::Temporary, now)
    }

    fn make_point(&mut self, new: PointOf, kind: PointKind, now: Option<u64>) -> Result<bool> {
        let (id, point) = (new.folder, new.point);
        let nested = self.volumes.nested(&self.files(id))?;
        self.change(|record| {
            let folder = record.folder_mut(id)?;
            folder.points.push(Point {
                id: point,
                created_at: now,
                kind,
                complete: false,
            });
            Ok(())
        })?;
        if let Err(error) = self.take(id, point) {
            self.drop_point(id, point)?;
            return Err(error);
        }
        let complete = !nested && !self.volumes.nested(&self.files(id))?;
        if complete {
            self.change(|record| {
                let points = &mut record.folder_mut(id)?.points;
                let made = points.iter_mut().find(|known| known.id == point);
                made.ok_or(Error::NotFound)?.complete = true;
                Ok(())
            })?;
        }
        Ok(complete)
    }

    /// Also in Removed: a copy can end after its folder went there.
    pub fn remove_point(&mut self, id: Uuid, point: Uuid, typed: &str) -> Result<()> {
        let folder = self.record.folder(id)?;
        folder.point(point)?;
        folder.confirm(typed)?;
        self.drop_point(id, point)
    }

    /// Make a new folder from a point. No application or person may open it yet, and the present
    /// files do not change.
    pub fn restore_point(
        &mut self,
        from: PointOf,
        name: String,
        by: impl Into<By>,
    ) -> Result<Uuid> {
        let by = by.into();
        if let Some(made) = self.made_before(by) {
            return made;
        }
        let (id, point) = (from.folder, from.point);
        let folder = self.record.active(id)?;
        if folder.point(point)?.kind == PointKind::Temporary || self.is_deleted(point) {
            return Err(Error::NotFound);
        }
        let limit = folder.limit_bytes;
        let path = self.point_path(id, point);
        if !path.try_exists()? {
            return Err(Error::Missing);
        }
        let wanted = Wanted {
            name,
            limit_bytes: limit,
            by,
        };
        let new = self.build(wanted, &Origin::Point(&path))?;
        self.change(|record| {
            record.folder_mut(id)?.shares_bytes = true;
            Ok(())
        })?;
        Ok(new)
    }

    /// Give a new folder the files of a point. They stay where only root can enter until the copies
    /// that were not complete are out. After a stop before that the folder has no files, and its
    /// erase finds the rest there.
    pub(super) fn copy_point(&self, id: Uuid, point: &Path) -> Result<()> {
        let apart = self.directory(id).join(NESTED);
        nested::make_apart(&self.volumes, &apart)?;
        let name = fresh_name()?;
        let copy = apart.join(OsStr::from_bytes(name.as_bytes()));
        self.volumes.snapshot(point, &copy, Snapshot::Writable)?;
        partial::erase_copies(&self.volumes, &File::open(&copy)?.into())?;
        let (from, to) = (File::open(&apart)?, File::open(self.directory(id))?);
        let from = Place {
            directory: from.as_fd(),
            name: &name,
        };
        let to = Place {
            directory: to.as_fd(),
            name: c"data",
        };
        self.volumes.move_volume(from, to)
    }

    /// The daily work of one folder: its point of today and the outdated ones, or a day in
    /// Removed.
    pub fn daily(&mut self, id: Uuid, now: u64) -> Result<()> {
        if self.record.folder(id)?.removed.is_some() {
            return self.count_day(id, now);
        }
        for point in self.lost_copies(id, now)? {
            self.drop_point(id, point)?;
        }
        self.forget_lost_points()?;
        let folder = self.record.folder(id)?;
        if self.is_copied(folder, now)? {
            return Err(Error::Copying);
        }
        if !retention::made_today(&folder.points, now) {
            self.add_daily_point(id, now)?;
        }
        for point in retention::outdated(&self.record.folder(id)?.points) {
            self.drop_point(id, point)?;
        }
        self.notes.folders.entry(id).or_default().missed = None;
        self.save_notes();
        Ok(())
    }

    fn take(&self, id: Uuid, point: Uuid) -> Result<()> {
        let points = self.points_directory(id);
        if !points.try_exists()? {
            fs::create_dir(&points)?;
            self.volumes.enclose(&points, false)?;
        }
        let path = self.point_path(id, point);
        self.volumes
            .snapshot(&self.files(id), &path, Snapshot::ReadOnly)
    }

    pub(super) fn drop_point(&mut self, id: Uuid, point: Uuid) -> Result<()> {
        self.delete_if_there(&self.point_path(id, point))?;
        self.volumes.commit()?;
        self.forget_points(&[point]);
        Ok(())
    }

    /// The points of copies that no copy uses any more. Dates do not count here: a clock that jumps
    /// would take the point from a copy that reads it.
    fn lost_copies(&mut self, id: Uuid, now: u64) -> Result<Vec<Uuid>> {
        let mut copies: Vec<_> = retention::of_copies(&self.record.folder(id)?.points).collect();
        if copies.is_empty() {
            return Ok(copies);
        }
        for point in &copies {
            let seen = self.notes.copies.entry(*point).or_default();
            seen.count(retention::day(now));
        }
        self.save_notes();
        copies.retain(|point| self.notes.copies[point].days > DAYS_OF_A_COPY);
        if !copies.is_empty() && self.volumes.runs(BACKUP)? {
            copies.clear();
        }
        Ok(copies)
    }

    pub(super) fn points_directory(&self, id: Uuid) -> PathBuf {
        self.directory(id).join("points")
    }

    pub(super) fn point_path(&self, id: Uuid, point: Uuid) -> PathBuf {
        self.points_directory(id).join(point.to_string())
    }
}
