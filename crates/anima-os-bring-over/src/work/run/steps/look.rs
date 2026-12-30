//! The two walks through the source: the check, and the copy, which is a check too.
use std::{collections::BTreeSet, os::fd::AsFd as _, os::fd::OwnedFd};

use super::{Found, Run, shared};
use crate::{
    Error, Result,
    engine::{
        Amount, Finished,
        again::Again,
        copying::Copying,
        skips::{Missing, Skips},
        staging::{Staging, taken_names},
        survey::{Copied, Survey, Tally},
        walk::{Left, top_names, walk},
    },
    path::SourcePath,
    private,
    work::{Changed, Check, Origin, supply::Supply},
};

impl Run<'_> {
    /// Only reads. It counts what would come and lists what would not. The answer is whether there is
    /// anything to bring.
    pub(super) fn check(&mut self) -> Result<bool> {
        let folder = self.shelf()?;
        let shared = shared(&folder.path)?;
        let password = self.record.password(self.setting)?;
        let from = self.record.from.clone();
        let mut supply = Supply::new(self.setting.host, &from, password.as_ref());
        // At the first check, a choice that cannot come is a mistake. Later it is a change.
        let first = self.record.changed.is_none();
        let (taken, mut tally) = self.taken(&shared, &mut supply)?;
        self.record.taken = taken;
        let staging = Staging::find(shared, self.record.id, self.record.staging)?;
        if staging.is_some() {
            self.open_finished()?;
        }
        let (mut kept, mut opened) = (Amount::default(), false);
        let (pulse, mut missing) = (&mut self.pulse, BTreeSet::new());
        for (index, pick) in self.record.chosen() {
            let top = match supply.chosen(&pick.path, first)? {
                Ok(top) => top,
                Err(why) => {
                    tally.left(pick.path.as_str(), why);
                    continue;
                }
            };
            let (passed, parts) = self.record.passed_by(pick);
            let rule = if first {
                Missing::Known(&[])
            } else {
                Missing::Tell
            };
            let mut skips = Skips::new(&pick.path, &parts, &passed, rule);
            let supply_times = supply.true_times;
            let mut connect = |path: &str| supply.again(path);
            let mut again = Again::new(&mut connect, &mut self.trouble, self.setting.reading);
            let mut beat = |_: Amount| pulse.beat(Amount::default());
            if let Some(finished) = &mut self.finished {
                finished.true_times = supply_times;
            }
            let copied = staging.as_ref().zip(self.finished.as_ref());
            let mut survey = Survey::new(tally, &mut beat);
            survey.kept = kept;
            survey.copied = copied.map(|(staging, finished)| Copied {
                staging,
                finished,
                index,
                top: &pick.path,
            });
            walk(top, &pick.path, (&mut skips, &mut again), &mut survey)?;
            (tally, kept, opened) = (survey.tally, survey.kept, true);
            missing.append(&mut skips.missing);
        }
        self.record.kept = kept;
        let mut check = Check::new(tally, supply.unclean, missing);
        check.compare(folder.free, self.record.kept);
        self.record.check = Some(check);
        Ok(opened || !self.record.placed.is_empty())
    }

    fn open_finished(&mut self) -> Result<()> {
        if self.finished.is_none() {
            let list = self.setting.finished(self.record.id);
            self.finished = Some(Finished::open(&list)?);
        }
        Ok(())
    }

    /// The names that the shared folder has already, and a tally with them. At the first check it
    /// is an error when nothing else is left.
    fn taken(
        &self,
        shared: &OwnedFd,
        supply: &mut Supply<'_>,
    ) -> Result<(BTreeSet<SourcePath>, Tally)> {
        let picks = &self.record.picks;
        let mut wanted: Vec<_> = picks.iter().map(|pick| pick.path.clone()).collect();
        if let [pick] = &picks[..]
            && pick.path.is_whole()
        {
            let names = top_names(&supply.folder(&pick.path)?)?.into_iter();
            wanted = names.map(SourcePath::try_from).collect::<Result<_>>()?;
            wanted.retain(|path| !pick.skip.contains(path));
        }
        wanted.retain(|path| !self.record.placed.contains(path));
        let mut names = taken_names(shared.as_fd())?;
        let all = wanted.len();
        // Two names of a drive can differ in their capital letters only. The first one comes.
        wanted.retain(|path| !names.insert(path.last().to_lowercase()));
        if all > 0 && wanted.len() == all && self.record.check.is_none() {
            return Err(Error::NameTaken);
        }
        let mut tally = Tally::default();
        for path in &wanted {
            tally.left(path.as_str(), Left::NameTaken);
        }
        Ok((wanted.into_iter().collect(), tally))
    }

    /// Copy into the private folder, where nobody sees the files yet.
    pub(super) fn copy(&mut self) -> Result<Found> {
        let _only = self.wait_for_turn()?;
        let folder = self.shelf()?;
        let shared = shared(&folder.path)?;
        let password = self.record.password(self.setting)?;
        let from = self.record.from.clone();
        let mut supply = Supply::new(self.setting.host, &from, password.as_ref());
        let (taken, tally) = self.taken(&shared, &mut supply)?;
        self.record.taken = taken;
        let staging = Staging::open(shared, self.record.id, self.record.staging)?;
        self.record.staging = Some(staging.inode()?);
        self.save()?;
        self.open_finished()?;
        let finished = self.finished.as_mut().ok_or(Error::Records)?;
        // A person can take a drive away between two passes and change it at another computer. A
        // server that did not answer for a moment is as after a long copy without a break.
        if matches!(from, Origin::Drive { .. }) {
            finished.forget_this_run();
        }
        let approved = self.record.check.clone().ok_or(Error::NotReady)?;
        let known = approved.missing.clone();
        self.pulse.total = approved.bytes;
        let (pulse, mut missing) = (&mut self.pulse, BTreeSet::new());
        let mut beat = |done| pulse.beat(done);
        let mut copying = Copying::new(&staging, self.setting.access, finished, &mut beat);
        copying.tally = tally;
        let mut brought = Vec::new();
        for (index, pick) in self.record.chosen() {
            let top = match supply.known_folder(&pick.path)? {
                Ok(top) => top,
                Err(why) => {
                    copying.tally.left(pick.path.as_str(), why);
                    continue;
                }
            };
            let (passed, parts) = self.record.passed_by(pick);
            let mut skips = Skips::new(&pick.path, &parts, &passed, Missing::Known(&known));
            let times = supply.true_times;
            let mut connect = |path: &str| supply.again(path);
            let mut again = Again::new(&mut connect, &mut self.trouble, self.setting.reading);
            copying.finished.true_times = times;
            copying.bring(index, (top, &pick.path), (&mut skips, &mut again))?;
            missing.append(&mut skips.missing);
            brought.push((index, pick.path.clone()));
        }
        let mut now = Check::new(copying.tally.clone(), supply.unclean, missing);
        if approved.agrees(&now) {
            sweep(&copying, &brought)?;
            return self.agreed(&staging, &brought);
        }
        // Each file of the new check was copied or found safe in this pass.
        self.record.kept = copying.tally.found;
        now.compare(folder.free, self.record.kept);
        self.record.changed = Some(Changed::new(&approved, self.record.placed_amount));
        self.record.check = Some(now);
        if brought.is_empty() && self.record.placed.is_empty() {
            return Ok(Found::Nothing);
        }
        Ok(Found::Changed)
    }

    /// Note what gets which name.
    fn agreed(&self, staging: &Staging, brought: &[(usize, SourcePath)]) -> Result<Found> {
        let spots = self.spots(staging, brought)?;
        if spots.is_empty() && self.record.placed.is_empty() {
            return Ok(Found::Nothing);
        }
        private::write(&self.setting.placing(self.record.id), &spots)?;
        Ok(Found::Agreed)
    }
}

/// Erase what is not in this pass. What gets a name is then what was counted.
fn sweep(copying: &Copying<'_>, brought: &[(usize, SourcePath)]) -> Result<()> {
    let mut files = 0;
    for (index, path) in brought {
        files += copying.sweep(*index, path)?;
    }
    if files != copying.tally.found.files {
        return Err(Error::Folder);
    }
    Ok(())
}
