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
use std::{collections::HashSet, fs::File};
use uuid::Uuid;

/// So many removals show whether more of them help.
const TRIES: usize = 3;
/// A deleted volume of another program can wait for days, because something still uses it.
const OTHERS: u64 = 3600;
const BRING_OVER: &str = "anima-bring-over@*.service";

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
        let Some(space) = self.measure(now)? else {
            return Ok(Step::Waiting);
        };
        self.heal(space);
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
        self.volumes.runs(BRING_OVER)
    }

    /// A stop between two steps can leave a daily point in the record that is not on the drive. It
    /// must not count as the point of its day, or as the newest one.
    pub(super) fn forget_lost_points(&mut self) -> Result<()> {
        let mut lost = Vec::new();
        let going = self.notes.room.removing.as_ref().map(|gone| gone.point);
        for folder in &self.record.folders {
            // Without the files, the whole folder is away and not only a point.
            if folder.erase_began() || !self.files(folder.id).try_exists()? {
                continue;
            }
            for (point, _) in retention::daily(&folder.points) {
                // The point that goes now is forgotten when its delete is written.
                if Some(point) != going && !self.point_path(folder.id, point).try_exists()? {
                    lost.push(point);
                }
            }
        }
        if lost.is_empty() {
            return Ok(());
        }
        self.forget_points(&lost);
        Ok(())
    }

    /// The notes only explain. A drive with no space for them must still get its space back.
    pub(super) fn save_notes(&mut self) {
        let record = &self.record;
        let known = |id: &Uuid| record.folder(*id).is_ok();
        self.notes.folders.retain(|id, _| known(id));
        let points = record.folders.iter().flat_map(|folder| &folder.points);
        let points: HashSet<_> = points.map(|point| point.id).collect();
        self.notes.copies.retain(|id, _| points.contains(id));
        if let Err(error) = self.notes.save(&self.notes_path) {
            eprintln!("anima-os-folders: the notes of the daily run: {error}");
        }
    }

    /// The space of the drive, after the last removal is written and counted. `None` while the drive
    /// still gives space back.
    fn measure(&mut self, now: u64) -> Result<Option<Space>> {
        let clearing = self.volumes.clearing()?;
        if let Some(gone) = &self.notes.room.removing
            && (clearing.contains(&gone.volume) || !self.is_written())
        {
            return Ok(None);
        }
        let space = self.volumes.space()?;
        self.finish_removal(space);
        let room = &mut self.notes.room;
        if clearing.is_empty() {
            room.others_since = None;
            return Ok(Some(space));
        }
        let since = *room.others_since.get_or_insert(now);
        Ok((now.abs_diff(since) >= OTHERS).then_some(space))
    }

    /// The drive counts the space of a deleted point as free only after this. A drive that is busy
    /// or refuses is asked again at the next look, so that no other request waits for it.
    fn is_written(&self) -> bool {
        self.volumes.flush().unwrap_or_else(|error| {
            eprintln!("anima-os-folders: a removed point is not written yet: {error}");
            false
        })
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
        // The delete is written, so no power loss brings back a point that the record does not know.
        self.forget_points(&[gone.point]);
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
            state if state != State::Removing && !space.is_low() => state,
            State::Enough => State::Removing,
            State::Removing | State::NoMorePoints if self.goes_on(space) => State::Removing,
            _ => {
                let (held, worth) = (self.held(now), space.missing() / 10);
                if held.may_go >= worth {
                    State::Removing
                } else if held.stays >= worth {
                    State::KeptPoints
                } else {
                    State::OtherFiles
                }
            }
        }
    }

    /// Whether the last removals gave enough back to be worth the loss of more points.
    fn goes_on(&self, space: Space) -> bool {
        let freed = &self.notes.room.freed;
        let sum = freed.iter().copied().fold(0, u64::saturating_add);
        // Three points in a row with less than this need hundreds more to reach the goal.
        freed.len() < TRIES || sum >= space.missing() / 100
    }

    fn next_to_go(&self, now: u64) -> Result<Option<PointOf>> {
        let mut oldest = None;
        for folder in &self.record.folders {
            if folder.erase_began() || self.is_copied(folder, now)? {
                continue;
            }
            // Within a folder the order of the record counts, because a date can be wrong.
            if let Some((point, created_at)) = retention::removable(&folder.points, now).first() {
                let (folder, point) = (folder.id, *point);
                let known = oldest.get_or_insert((*created_at, PointOf { folder, point }));
                if *created_at < known.0 {
                    *known = (*created_at, PointOf { folder, point });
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
            // A new daily point is a new one to try, and no new reason to try.
            if ![State::Removing, State::NoMorePoints].contains(&state) {
                room.freed.clear();
            }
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
        self.volumes.delete(&path)?;
        Ok(Step::Removed)
    }

    /// Make the point of today. A new point costs nothing on its day, but it holds what changes
    /// later. So on a drive with low space it takes the place of the oldest one that is not young.
    /// Without that, the newest point would hold deleted files for as long as space is low.
    pub(super) fn add_daily_point(&mut self, id: Uuid, now: u64) -> Result<()> {
        let mut space = self.volumes.space()?;
        if space.is_low() {
            space = self.measure(now)?.ok_or(Error::Busy)?;
        }
        if !space.is_low() {
            self.add_point(id, PointKind::Daily, Some(now))?;
            return Ok(());
        }
        let settled = retention::settled(&self.record.folder(id)?.points, now);
        // When other files fill the drive, a new point in place of an old one gives nothing back.
        let helps = self.notes.room.state != State::OtherFiles;
        let Some((point, _)) = settled.first().filter(|_| helps) else {
            return Err(Error::NoSpace(FULL));
        };
        let (folder, point) = (id, *point);
        self.add_point(id, PointKind::Daily, Some(now))?;
        self.remove_for_space(PointOf { folder, point }, space, now)?;
        Ok(())
    }
}
