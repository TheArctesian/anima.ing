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
    work::{Changed, Outcome, Phase, Problem, journal_error, name, now},
};
use place::Placed;

/// Open the files of a shared folder. Only root can change the path to them.
pub(in crate::work) fn shared(path: &Path) -> Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    open(path, flags, Mode::empty()).map_err(Error::at_folder)
}

/// What a copy found.
enum Copied {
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
                    self.patiently(Self::check)?;
                    self.ask();
                }
                Phase::Ready => {
                    self.require_no_cancel()?;
                    return Ok(None);
                }
                Phase::Copying => self.copying()?,
                Phase::Placing => {
                    self.step("place", false)?;
                    let before = self.record.placed_amount;
                    match self.patiently(Self::place)? {
                        Placed::All => {
                            let done = self.record.done.get_or_insert_default();
                            done.files += before.files;
                            done.bytes += before.bytes;
                            self.record.phase = Phase::Ending(Outcome::Done);
                        }
                        Placed::Some => self.check_again(before),
                        Placed::Lost => {
                            self.record.error = Some(Problem::from(Error::Folder));
                            return Ok(Some(Outcome::Failed));
                        }
                    }
                }
            }
            self.save()?;
        }
    }

    fn copying(&mut self) -> Result<()> {
        self.begin("copy", true)?;
        let copied = self.patiently(Self::copy);
        self.record.done = Some(self.pulse.seen);
        match copied {
            Ok(Copied::Agreed) => {
                // From here on it cannot be cancelled. An earlier wish still counts.
                self.begin("place", false)?;
                self.record.phase = Phase::Placing;
            }
            Ok(Copied::Changed) => self.ask(),
            Ok(Copied::Nothing) => {
                let why = if self.record.taken.is_empty() {
                    Error::NotFound("The source has nothing of the choice any more.")
                } else {
                    Error::NameTaken
                };
                self.record.error = Some(Problem::from(why));
                self.ask();
            }
            // The copy stopped before it could bring that part under another name.
            Err(Error::PartGone) => self.check_again(self.record.placed_amount),
            Err(error) => return Err(error),
        }
        Ok(())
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
