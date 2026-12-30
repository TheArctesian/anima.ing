//! The two walks through the source: the check, and the copy, which is a check too.
use std::{collections::BTreeSet, os::fd::AsFd as _, os::fd::OwnedFd};

use super::{Copied, Run, shared};
use crate::{
    Error, Result,
    engine::{
        Amount, Finished,
        again::Again,
        copying::Copying,
        skips::{Missing, Skips},
        staging::{Staging, taken_names},
        survey::{Survey, Tally},
        walk::{Left, top_names, walk},
    },
    path::SourcePath,
    private,
    work::{Changed, Check, supply::Supply},
};

impl Run<'_> {
    /// Only reads. It counts what would come and lists what would not.
    pub(super) fn check(&mut self) -> Result<()> {
        let folder = self.shelf()?;
        let shared = shared(&folder.path)?;
        let password = self.record.password(self.setting)?;
        let from = self.record.from.clone();
        let mut supply = Supply::new(self.setting.host, &from, password.as_ref());
        // At the first check, a choice that cannot come is a mistake. Later it is a change.
        let first = self.record.changed.is_none();
        let (taken, mut tally) = self.taken(&shared, &mut supply)?;
        self.record.taken = taken;
        let (pulse, mut missing) = (&mut self.pulse, BTreeSet::new());
        for (_, pick) in self.record.chosen() {
            let top = if first {
                Ok(supply.folder(&pick.path)?)
            } else {
                supply.known_folder(&pick.path)?
            };
            let top = match top {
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
            let mut connect = |path: &str| supply.again(path);
            let mut again = Again::new(&mut connect, &mut self.trouble, self.setting.reading);
            let mut beat = |_: Amount| pulse.beat(Amount::default());
            let mut survey = Survey {
                tally,
                pulse: &mut beat,
            };
            walk(top, &pick.path, (&mut skips, &mut again), &mut survey)?;
            tally = survey.tally;
            missing.append(&mut skips.missing);
        }
        if let Some(staging) = Staging::find(shared, self.record.id, self.record.staging)? {
            self.record.kept = staging.amount(None)?;
        }
        let mut check = Check::new(tally, supply.unclean, missing);
        check.compare(folder.free, self.record.kept);
        self.record.check = Some(check);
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
    pub(super) fn copy(&mut self) -> Result<Copied> {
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
        let finished = Finished::open(&self.setting.finished(self.record.id))?;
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
            let mut connect = |path: &str| supply.again(path);
            let mut again = Again::new(&mut connect, &mut self.trouble, self.setting.reading);
            copying.bring(index, (top, &pick.path), (&mut skips, &mut again))?;
            missing.append(&mut skips.missing);
            brought.push((index, pick.path.clone()));
        }
        let mut now = Check::new(copying.tally.clone(), supply.unclean, missing);
        if approved.agrees(&now) {
            let mut files = 0;
            for (index, path) in &brought {
                files += copying.sweep(*index, path)?;
            }
            // What gets a name is what was counted.
            if files != now.files {
                return Err(Error::Folder);
            }
            let spots = self.spots(&staging, &brought)?;
            if spots.is_empty() && self.record.placed.is_empty() {
                return Ok(Copied::Nothing);
            }
            private::write(&self.setting.placing(self.record.id), &spots)?;
            return Ok(Copied::Agreed);
        }
        self.record.kept = staging.amount(None)?;
        now.compare(folder.free, self.record.kept);
        self.record.changed = Some(Changed::new(&approved, self.record.placed_amount));
        self.record.check = Some(now);
        Ok(Copied::Changed)
    }
}
