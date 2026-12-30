//! Room on a drive that is nearly full: the server removes daily points by itself, the oldest first.
//!
//! Each call is one short step, so that other requests and maintenance run between. A deleted point
//! gives its space back only later, and no second one goes before that.
use super::{FULL, Folders, PointOf, files::partial};
use crate::{
    Error, Result,
    record::{
        Folder, PointKind,
        notes::{Missed, Removing, State, Why},
    },
    reserve::Space,
    retention,
    volumes::Volumes,
};
use serde::Serialize;
use std::fs::File;
use uuid::Uuid;

/// So many removals show whether more of them help.
const TRIES: usize = 3;
/// A deleted volume of another program can wait for days, because something still uses it.
const OTHERS: u64 = 3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Nothing to do.
    Enough,
    /// A point went. Ask again after a moment.
    Removed,
    /// The drive still gives space back. Ask again after a moment.
    Waiting,
    /// Space is low, and the server removes nothing more by itself.
    Kept,
}

impl<V: Volumes> Folders<V> {
    pub fn make_room(&mut self, now: u64) -> Result<Step> {
        if self.still_clearing(now)? {
            return Ok(Step::Waiting);
        }
        if self.notes.room.removing.is_some() {
            // The drive counts the space as free only after this.
            self.volumes.commit()?;
        }
        let space = self.volumes.space()?;
        self.finish_removal(space);
        self.forget_lost_points()?;
        let next = self.next_to_go(now)?;
        let state = match self.judge(space, now) {
            State::Removing if next.is_none() => State::NoMorePoints,
            state => state,
        };
        self.enter(state, now);
        match (state, next) {
            (State::Enough, _) => Ok(Step::Enough),
            (State::Removing, Some(next)) => self.remove_for_space(next, space, now),
            _ => Ok(Step::Kept),
        }
    }

    pub fn note_missed(&mut self, id: Uuid, code: Why, at: Option<u64>) -> Result<()> {
        self.record.folder(id)?;
        let days = self.notes.folders.entry(id).or_default();
        days.missed = Some(Missed { code, at });
        self.save_notes();
        Ok(())
    }

    /// Whether a copy reads or fills the folder now. The server then leaves its points alone.
    pub(super) fn is_copied(&self, folder: &Folder, now: u64) -> Result<bool> {
        if retention::is_copied(&folder.points, now) {
            return Ok(true);
        }
        let files = self.files(folder.id);
        if !files.try_exists()? || partial::copies(&File::open(files)?.into())?.is_empty() {
            return Ok(false);
        }
        // A copy that waits or was interrupted leaves the same files.
        self.volumes.brings_over()
    }

    /// A stop between two steps can leave a daily point in the record that is not on the drive. It
    /// must not count as the point of its day, or as the newest one.
    pub(super) fn forget_lost_points(&mut self) -> Result<()> {
        let mut lost = Vec::new();
        for folder in &self.record.folders {
            // Without the files, the whole folder is away and not only a point.
            if folder.erase_began() || !self.files(folder.id).try_exists()? {
                continue;
            }
            for (point, _) in retention::daily(&folder.points) {
                if !self.point_path(folder.id, point).try_exists()? {
                    lost.push(point);
                }
            }
        }
        if lost.is_empty() {
            return Ok(());
        }
        self.change(|record| {
            for folder in &mut record.folders {
                folder.points.retain(|point| !lost.contains(&point.id));
            }
            Ok(())
        })
    }

    /// The notes only explain. A drive with no space for them must still get its space back.
    pub(super) fn save_notes(&mut self) {
        let record = &self.record;
        let known = |id: &Uuid| record.folder(*id).is_ok();
        self.notes.folders.retain(|id, _| known(id));
        if let Err(error) = self.notes.save(&self.notes_path) {
            eprintln!("anima-os-folders: the notes of the daily run: {error}");
        }
    }

    fn still_clearing(&mut self, now: u64) -> Result<bool> {
        let clearing = self.volumes.clearing()?;
        let room = &mut self.notes.room;
        let ours = room.removing.as_ref().map(|removing| removing.volume);
        if ours.is_some_and(|ours| clearing.contains(&ours)) {
            return Ok(true);
        }
        if clearing.is_empty() {
            room.others_since = None;
            return Ok(false);
        }
        let since = *room.others_since.get_or_insert(now);
        Ok(now.abs_diff(since) < OTHERS)
    }

    /// Count the point that went last, also when a stop came after it.
    fn finish_removal(&mut self, space: Space) {
        let Some(gone) = self.notes.room.removing.take() else {
            return;
        };
        let there = self.point_path(gone.folder, gone.point).try_exists();
        if there.unwrap_or(true) {
            return;
        }
        // Other programs write at the same time, so the free space alone can hide the help.
        let measured = space.free.saturating_sub(gone.free_before);
        let freed = &mut self.notes.room.freed;
        freed.push(measured.max(gone.alone.unwrap_or(0)));
        if freed.len() > TRIES {
            freed.remove(0);
        }
        if self.record.folder(gone.folder).is_ok() {
            self.notes.count_removed(gone.folder, gone.at);
        }
        self.save_notes();
    }

    fn judge(&self, space: Space, now: u64) -> State {
        let room = &self.notes.room;
        if space.missing() == 0 {
            return State::Enough;
        }
        match room.state {
            state @ (State::Enough | State::OtherFiles | State::NoMorePoints)
                if !space.is_low() =>
            {
                state
            }
            State::Removing | State::OtherFiles if !self.helps(space, now) => State::OtherFiles,
            _ => State::Removing,
        }
    }

    /// Whether removing more points can give enough back to be worth their loss.
    fn helps(&self, space: Space, now: u64) -> bool {
        let room = &self.notes.room;
        let untried = room.state == State::Removing && room.freed.len() < TRIES;
        let freed = room.freed.iter().copied().fold(0, u64::saturating_add);
        // Three points in a row with less than this need hundreds more to reach the goal.
        let enough = room.state == State::Removing && freed >= space.missing() / 100;
        untried || enough || self.held(now) >= space.missing() / 10
    }

    /// At least so many bytes are only in points that may go. One large file that a person deleted
    /// is in many points, and gives nothing back before the last of them goes.
    fn held(&self, now: u64) -> u64 {
        let folders = self.record.folders.iter();
        let held = folders.filter_map(|folder| {
            if folder.erase_began() || self.is_copied(folder, now).unwrap_or(true) {
                return None;
            }
            let used = |point| self.volumes.used(&self.point_path(folder.id, point));
            // The newest point stays, so what it holds too does not come back.
            let stays = used(retention::newest(&folder.points)?.id)?;
            let points = retention::removable(&folder.points);
            let largest = points.filter_map(|(point, _)| used(point)).max()?;
            Some(largest.saturating_sub(stays))
        });
        held.fold(0, u64::saturating_add)
    }

    fn next_to_go(&self, now: u64) -> Result<Option<PointOf>> {
        let mut oldest = None;
        for folder in &self.record.folders {
            if folder.erase_began() || self.is_copied(folder, now)? {
                continue;
            }
            for (point, created_at) in retention::removable(&folder.points) {
                let folder = folder.id;
                let known = oldest.get_or_insert((created_at, PointOf { folder, point }));
                if created_at < known.0 {
                    *known = (created_at, PointOf { folder, point });
                }
            }
        }
        Ok(oldest.map(|(_, point)| point))
    }

    fn enter(&mut self, state: State, now: u64) {
        let room = &mut self.notes.room;
        if room.state != state {
            room.state = state;
            room.since = Some(now);
            room.freed.clear();
            self.save_notes();
        }
    }

    fn remove_for_space(&mut self, next: PointOf, space: Space, now: u64) -> Result<Step> {
        let path = self.point_path(next.folder, next.point);
        self.notes.room.removing = Some(Removing {
            folder: next.folder,
            point: next.point,
            volume: self.volumes.number(&path)?,
            at: now,
            free_before: space.free,
            alone: self.volumes.alone(&path),
        });
        self.save_notes();
        self.drop_point(next.folder, next.point)?;
        Ok(Step::Removed)
    }

    /// Make the point of today. A new point costs nothing on its day, but it holds what changes
    /// later. So on a drive with low space it takes the place of the oldest one. Without that, the
    /// newest point would hold deleted files for as long as space is low.
    pub(super) fn add_daily_point(&mut self, id: Uuid, now: u64) -> Result<()> {
        let folder = self.record.folder(id)?;
        let oldest = retention::daily(&folder.points).min_by_key(|(_, created_at)| *created_at);
        let low = self.volumes.space()?.is_low();
        if low && oldest.is_none() {
            return Err(Error::NoSpace(FULL));
        }
        if low && self.still_clearing(now)? {
            return Err(Error::Busy);
        }
        self.add_point(id, PointKind::Daily, Some(now))?;
        if let (true, Some((oldest, _))) = (low, oldest) {
            self.drop_point(id, oldest)?;
            self.notes.count_removed(id, now);
        }
        Ok(())
    }
}
