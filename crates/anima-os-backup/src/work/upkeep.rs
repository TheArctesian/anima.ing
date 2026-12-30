//! Work that keeps the copies useful: a monthly test that files come back, and a monthly delete
//! of old copies.
mod retention;
mod sample;
mod share;
mod suspect;
mod trial;

use anima_os_jobs::StartedBy;
use uuid::Uuid;

use super::{
    Answered, Backup,
    config::{Chosen, Config},
    copying::require_on,
    places::{cleanup, cleanup_due},
    running::{Begun, Entered, Running},
};
use crate::{
    answer::Cleaned,
    failure::{Failure, Reason},
};
pub(super) use trial::untested;

impl Backup<'_> {
    /// Lets the cleanup of a place go on after a large change or a failed test.
    ///
    /// # Errors
    /// The place does not exist, copies to it are off, or the clock of the server is not set.
    pub fn agree(&self, id: Uuid, job: Option<Uuid>) -> Result<Answered<Cleaned>, Failure> {
        self.clean_with(id, job, true)
    }

    /// Deletes the copies that are no longer needed, when the last cleanup is a month old.
    ///
    /// # Errors
    /// The place is away, copies to it are off, or the clock of the server is not set.
    pub fn clean(&self, id: Uuid, job: Option<Uuid>) -> Result<Answered<Cleaned>, Failure> {
        self.clean_with(id, job, false)
    }

    fn clean_with(
        &self,
        id: Uuid,
        job: Option<Uuid>,
        agreed: bool,
    ) -> Result<Answered<Cleaned>, Failure> {
        let place = self.config()?.place(id)?.clone();
        require_on(&place)?;
        if !(self.clock)().set {
            return Err(Reason::ClockNotSet.into());
        }
        let (_lock, mut running) =
            match self.enter(("backup-cleanup", &place.name), job, StartedBy::Person)? {
                Entered::New(lock, running) => (lock, running),
                Entered::Same(same) => return Ok(Answered::Same(same)),
            };
        if agreed {
            self.remember(id, |known| {
                known.held = false;
                known.test_failed = false;
            })?;
        }
        let removed = self.delete_old(&place, &mut running);
        running.end(
            removed.as_ref().err().map(|failure| failure.reason),
            self.now(),
        )?;
        Ok(Answered::Done(Cleaned {
            place: id,
            cleanup: cleanup(&place, &self.known(id)?, (self.clock)()),
            removed: removed?,
        }))
    }

    /// Records what is on the server now, and corrects what an earlier, wrong clock recorded.
    pub(super) fn look_around(&self) -> Result<Config, Failure> {
        let clock = (self.clock)();
        let mut state = self.state()?;
        state.apps = self.host.apps();
        state.drop_future(clock);
        state.write(&self.paths.record())?;
        let mut config = self.config()?;
        if clock.set && config.drop_future(self.now()) {
            config.write(&self.paths.config())?;
        }
        Ok(config)
    }

    /// The caller holds the lock.
    pub(super) fn clean_when_due(&self, place: &Chosen) -> Result<(), Failure> {
        let next = cleanup(place, &self.known(place.id)?, (self.clock)()).next_at;
        let due = next.is_some_and(|at| at <= self.now());
        if !due || !self.host.present(&place.file_system) {
            return Ok(());
        }
        let work = ("backup-cleanup", place.name.as_str());
        let Begun::New(mut running) = self.begin(work, None, StartedBy::Schedule)? else {
            return Ok(());
        };
        let now = (self.clock)().now;
        self.remember(place.id, |known| known.clean_tried = Some(now))?;
        let removed = self.delete_old(place, &mut running);
        // The job list shows a failure, and a call one day later tries again.
        running.end(removed.err().map(|failure| failure.reason), self.now())
    }

    fn may_clean(&self, place: &Chosen) -> Result<bool, Failure> {
        let due = cleanup_due(place, &self.known(place.id)?, (self.clock)());
        Ok(due.is_some_and(|due| due <= self.now()))
    }

    /// Nothing asks for an earlier cleanup, also not a full drive.
    fn delete_old(&self, place: &Chosen, running: &mut Running) -> Result<u64, Failure> {
        if !self.may_clean(place)? {
            return Ok(0);
        }
        let opened = self.open(place)?;
        running.step("removing-old-copies", self.now())?;
        let copies = opened.repository(self.engine).copies(None)?;
        let schedule = self.schedule()?;
        let old = retention::outdated(&copies, (self.clock)().now, schedule.time_zone);
        if !old.is_empty() {
            // Stored first, because only this tells later that contents without a copy are left.
            self.remember(place.id, |known| known.prune_pending = true)?;
        }
        let pending = self.known(place.id)?.prune_pending;
        self.watched(running, |_, stop| {
            let repository = self.engine.at(&opened.place, stop);
            if !old.is_empty() {
                repository.forget(&old)?;
            }
            if pending {
                repository.prune()?;
            }
            Ok(())
        })?;
        let now = (self.clock)().now;
        self.remember(place.id, |known| {
            known.cleaned = Some(now);
            known.prune_pending = false;
        })?;
        self.answered(&opened)?;
        Ok(u64::try_from(old.len()).unwrap_or(u64::MAX))
    }
}
