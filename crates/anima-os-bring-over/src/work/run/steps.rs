//! The steps of a job: check, copy, place.
//!
//! A person may erase the source after "done". So a copy gets its names only when the last look
//! at the source found exactly what the person agreed to. In each other case the job is "ready"
//! again with the new check, and what is safe already stays in the private folder.
mod look;
mod place;

use std::{os::fd::OwnedFd, path::Path};

use rustix::fs::{Mode, OFlags, open};

use super::Run;
use crate::{
    Error, Result, Wish,
    engine::Amount,
    host::Shelf,
    private,
    work::{Changed, NOTHING_LEFT, Outcome, Phase, Problem, journal_error, name, now},
};
use place::Placed;

/// Open the files of a shared folder. Only root can change the path to them.
pub(in crate::work) fn shared(path: &Path) -> Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    open(path, flags, Mode::empty()).map_err(Error::at_folder)
}

/// What a copy found.
enum Found {
    /// What the person agreed to.
    Agreed,
    /// Something else. The new check is in the record.
    Changed,
    /// Nothing can come, so it must not end as done.
    Nothing,
}

impl Run<'_> {
    /// The outcome, or `None` when a person must look at the check first.
    pub(super) fn steps(&mut self) -> Result<Option<Outcome>> {
        loop {
            match self.record.phase {
                Phase::Ending(outcome) => return Ok(Some(outcome)),
                Phase::Checking => {
                    self.begin("check", true)?;
                    let found = self.patiently(Self::check)?;
                    self.ask();
                    if !found {
                        self.record.error = Some(Problem::from(self.why_nothing()));
                    }
                }
                Phase::Ready => {
                    self.require_no_cancel()?;
                    return Ok(None);
                }
                Phase::Copying => self.copying()?,
                Phase::Placing => self.placing()?,
            }
            self.save()?;
        }
    }

    fn placing(&mut self) -> Result<()> {
        self.step("place", false)?;
        let before = self.record.placed_amount;
        let placed = self.require_no_cancel();
        let placed = match placed.and_then(|()| self.patiently(Self::place)) {
            // What has its name stays, and the rest goes.
            Err(Error::Stopped(_)) => self.look_after_stop()?,
            other => other?,
        };
        let stops = self.require_no_cancel().is_err();
        match placed {
            Placed::All => {
                let done = self.record.done.get_or_insert_default();
                done.files += before.files;
                done.bytes += before.bytes;
                self.record.phase = Phase::Ending(Outcome::Done);
            }
            _ if stops => self.record.phase = Phase::Ending(Outcome::Cancelled),
            Placed::Some => self.check_again(before),
            Placed::Lost => {
                self.record.error = Some(Problem::from(Error::Folder));
                self.record.phase = Phase::Ending(Outcome::Failed);
            }
        }
        Ok(())
    }

    fn copying(&mut self) -> Result<()> {
        self.begin("copy", true)?;
        self.pulse.can_pause = true;
        let copied = self.patiently(Self::copy);
        self.pulse.can_pause = false;
        self.record.done = Some(self.pulse.seen);
        match copied {
            Ok(Found::Agreed) => {
                // From here on it cannot be cancelled. An earlier wish still counts.
                self.begin("place", false)?;
                self.record.phase = Phase::Placing;
            }
            Ok(Found::Changed) => self.ask(),
            Ok(Found::Nothing) => {
                self.record.error = Some(Problem::from(self.why_nothing()));
                self.ask();
            }
            Err(Error::FolderFull) => {
                // The person sees the new numbers, and `resume` compares with them.
                if let Some(check) = &mut self.record.check {
                    let now = self.setting.host.shelf(self.record.folder);
                    check.free_bytes = now.ok().and_then(|now| now.free);
                    check.fits = Some(false);
                }
                return Err(Error::FolderFull);
            }
            // The copy stopped before it could bring that part under another name.
            Err(Error::PartGone) => self.check_again(self.record.placed_amount),
            Err(error) => return Err(error),
        }
        // A wish that came too late must not stop the next copy.
        private::remove(&self.setting.pause(self.record.id))
    }

    fn why_nothing(&self) -> Error {
        if self.record.taken.is_empty() {
            NOTHING_LEFT
        } else {
            Error::NameTaken
        }
    }

    /// A person must look at the check that is in the record.
    fn ask(&mut self) {
        if !self.record.placed.is_empty() {
            self.record.done = Some(self.record.placed_amount);
        }
        self.record.phase = Phase::Ready;
        self.record.wanted = false;
    }

    /// `before`: what was in the shared folder at the approval.
    fn check_again(&mut self, before: Amount) {
        let check = self.record.check.as_ref();
        self.record.changed = check.map(|check| Changed::new(check, before));
        self.record.phase = Phase::Checking;
    }

    fn begin(&mut self, step: &str, can_cancel: bool) -> Result<()> {
        self.step(step, can_cancel)?;
        self.require_no_cancel()
    }

    fn step(&mut self, step: &str, can_cancel: bool) -> Result<()> {
        let worker = &mut self.pulse.worker;
        worker
            .step(name(step)?, can_cancel, now())
            .map_err(journal_error)
    }

    fn require_no_cancel(&self) -> Result<()> {
        let wish = self.setting.cancel(self.record.id);
        if self.pulse.worker.record().cancel_requested || wish.exists() {
            return Err(Error::Stopped(Wish::Cancel));
        }
        Ok(())
    }

    fn shelf(&self) -> Result<Shelf> {
        let found = self.setting.host.shelf(self.record.folder)?;
        if found.removed {
            return Err(Error::FolderGone);
        }
        Ok(found)
    }

    /// One copy runs at a time. After a restart, a second one waits here.
    fn wait_for_turn(&self) -> Result<std::fs::File> {
        loop {
            if let Some(turn) = self.setting.try_lock("copying")? {
                return Ok(turn);
            }
            self.pulse.require_no_wish()?;
            std::thread::sleep(super::BEAT);
        }
    }
}
