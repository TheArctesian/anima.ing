//! The three steps of a job: check, copy, place.
use std::{collections::BTreeSet, os::fd::AsFd as _, os::fd::OwnedFd, path::Path};

use rustix::fs::{Mode, OFlags, open};

use super::Run;
use crate::{
    Error, Result, Wish,
    engine::{
        Amount, Finished,
        copying::Copying,
        staging::{Staging, taken_names},
        survey::{AllLeft, Survey},
        walk::{Left, Skips, top_names, walk},
    },
    host::Shelf,
    path::SourcePath,
    work::{Check, Outcome, Phase, journal_error, name, now, supply::Supply},
};

/// Open the files of a shared folder. Only root can change the path to them.
pub(in crate::work) fn shared(path: &Path) -> Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    open(path, flags, Mode::empty()).map_err(Error::at_folder)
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
                    self.record.phase = Phase::Ready;
                    self.record.wanted = false;
                }
                Phase::Ready => {
                    self.require_no_cancel()?;
                    return Ok(None);
                }
                Phase::Copying => {
                    self.begin("copy", true)?;
                    let copied = self.patiently(Self::copy);
                    self.record.done = Some(self.pulse.seen);
                    copied?;
                    // From here on it cannot be cancelled. An earlier wish still counts.
                    self.begin("place", false)?;
                    self.record.phase = Phase::Placing;
                }
                Phase::Placing => {
                    self.step("place", false)?;
                    self.patiently(Self::place)?;
                    self.record.phase = Phase::Ending(Outcome::Done);
                }
            }
            self.save()?;
        }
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
        if self.pulse.worker.record().cancel_requested {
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

    /// Only reads. It counts what would come and lists what would not.
    fn check(&mut self) -> Result<()> {
        let folder = self.shelf()?;
        let shared = shared(&folder.path)?;
        let password = self.record.password(self.setting)?;
        let from = self.record.from.clone();
        let mut supply = Supply::new(self.setting.host, &from, password.as_ref());
        self.record.taken = self.taken(&shared, &mut supply)?;
        let mut left = AllLeft::default();
        for path in &self.record.taken {
            left.add(path.as_str(), Left::NameTaken);
        }
        let pulse = &mut self.pulse;
        let mut beat = |_: Amount| pulse.beat(Amount::default());
        let mut survey = Survey {
            found: Amount::default(),
            left,
            pulse: &mut beat,
        };
        for (_, pick) in self.record.chosen() {
            let parts = self.record.passed_by(pick);
            let mut skips = Skips::new(&parts);
            let top = supply.folder(&pick.path)?;
            walk(top, &pick.path, &mut skips, &mut survey)?;
            if !skips.all_met() {
                return Err(Error::NotFound(
                    "A part to leave out is not at the source any more.",
                ));
            }
        }
        let Survey { found, left, .. } = survey;
        let mut check = Check {
            files: found.files,
            bytes: found.bytes,
            free_bytes: None,
            fits: None,
            left: left.shown,
            left_count: left.count,
        };
        check.compare(folder.free);
        self.record.check = Some(check);
        Ok(())
    }

    /// The names that the shared folder has already. It is an error when nothing else is left.
    fn taken(&self, shared: &OwnedFd, supply: &mut Supply<'_>) -> Result<BTreeSet<SourcePath>> {
        let picks = &self.record.picks;
        let mut wanted: Vec<_> = picks.iter().map(|pick| pick.path.clone()).collect();
        if let [pick] = &picks[..]
            && pick.path.is_whole()
        {
            let names = top_names(&supply.folder(&pick.path)?)?.into_iter();
            wanted = names.map(SourcePath::try_from).collect::<Result<_>>()?;
            wanted.retain(|path| !pick.skip.contains(path));
        }
        let mut names = taken_names(shared.as_fd())?;
        let all = wanted.len();
        // Two names of a drive can differ in their capital letters only. The first one comes.
        wanted.retain(|path| !names.insert(path.last().to_lowercase()));
        if all > 0 && wanted.len() == all {
            return Err(Error::NameTaken);
        }
        Ok(wanted.into_iter().collect())
    }

    /// Copy into the private folder, where nobody sees the files yet.
    fn copy(&mut self) -> Result<()> {
        let _only = self.wait_for_turn()?;
        let shared = shared(&self.shelf()?.path)?;
        let staging = Staging::open(shared, self.record.id, self.record.staging)?;
        self.record.staging = Some(staging.inode()?);
        self.save()?;
        let finished = Finished::open(&self.setting.finished(self.record.id))?;
        let password = self.record.password(self.setting)?;
        let mut supply = Supply::new(self.setting.host, &self.record.from, password.as_ref());
        let check = self.record.check.as_ref().ok_or(Error::NotReady)?;
        let pulse = &mut self.pulse;
        pulse.total = check.bytes;
        let mut beat = |done| pulse.beat(done);
        let mut copying = Copying::new(&staging, self.setting.access, finished, &mut beat);
        for (index, pick) in self.record.chosen() {
            let top = supply.folder(&pick.path)?;
            copying.bring(index, top, (&pick.path, &self.record.passed_by(pick)))?;
        }
        // The person agreed to what the check left out, and to no more.
        if copying.left + self.record.taken.len() as u64 > check.left_count {
            return Err(Error::SourceChanged);
        }
        Ok(())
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

    /// Give the finished folders their names. The maintenance lock is held only here, so that
    /// nobody removes the shared folder at the same time.
    fn place(&mut self) -> Result<()> {
        let _short = self.setting.host.short_step()?;
        let shared = shared(&self.shelf()?.path)?;
        let staging = Staging::find(shared, self.record.id, self.record.staging)?;
        // Without the private folder nobody can say that the files have their names.
        let staging = staging.ok_or(Error::Folder)?;
        if self.record.picks.iter().any(|pick| pick.path.is_whole()) {
            return staging.place_whole();
        }
        let names: Vec<_> = self
            .record
            .chosen()
            .map(|(index, pick)| (index, pick.path.last()))
            .collect();
        staging.place(&names)
    }
}
