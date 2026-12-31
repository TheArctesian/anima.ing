//! The monthly test: files of each thing come back into a folder that then goes away. A thing that
//! is too large for that gives a sample.
use std::{fs, path::Path};

use anima_os_jobs::StartedBy;
use chrono::Datelike as _;
use uuid::Uuid;

use super::{
    super::{
        Answered, Backup,
        browse::{has, thing_of, top_of},
        copying::require_on,
        people::{people_of, read_people},
        places::{MONTH, Opened, next_test},
        running::{Entered, Running, UNFINISHED},
    },
    sample::{Limits, Sample},
    share::Shares,
    suspect::{bring_back, look_again},
};
use crate::{
    answer::{HowTested, OnePlace, TestState, TestedThing},
    durable,
    failure::{Failure, Reason},
    restic::{Mark, Measured, Repository, Restored, StoredCopy},
    state::{SomeFiles, Suspect, Tested},
    thing::Thing,
};

/// Each test reads one of these parts of all contents.
pub(super) const TWELFTHS: u32 = 12;
/// A result counts until the next test is half a month late.
const DUE: i64 = MONTH + MONTH / 2;

/// A thing with copies, its newest complete one, and its last result.
struct Turn<'a> {
    thing: Thing,
    copy: Option<&'a StoredCopy>,
    last: Option<TestedThing>,
}

/// One test while it runs.
struct Trial<'a> {
    repository: &'a Repository<'a>,
    /// A folder for the files, which goes away.
    beside: &'a Path,
    running: &'a mut Running,
    /// What did not pass now.
    suspect: &'a mut Option<Suspect>,
}

impl Backup<'_> {
    /// Tests each place where the last test is a month old.
    ///
    /// # Errors
    /// The records cannot be read, or a test failed.
    pub fn test_due(&self) -> Result<(), Failure> {
        let mut first = Ok(());
        for place in self
            .config()?
            .places
            .iter()
            .filter(|place| place.copies_are_on())
        {
            let due = next_test(&self.known(place.id)?).is_some_and(|due| due <= self.now());
            if due && self.host.present(&place.file_system) {
                first = first.and(match self.test_by(place.id, None, StartedBy::Schedule) {
                    // The next call, a day later, asks again.
                    Err(failure) if failure.reason == Reason::Busy => Ok(()),
                    tested => tested.map(drop),
                });
            }
        }
        first
    }

    /// Brings files of the newest copies back, compares them, and reads a twelfth of all contents
    /// at the place.
    ///
    /// # Errors
    /// The place is away, or its copies did not pass. Too little space is an answer, not an error.
    pub fn test(&self, id: Uuid, job: Option<Uuid>) -> Result<Answered<OnePlace>, Failure> {
        self.test_by(id, job, StartedBy::Person)
    }

    fn test_by(
        &self,
        id: Uuid,
        job: Option<Uuid>,
        by: StartedBy,
    ) -> Result<Answered<OnePlace>, Failure> {
        let place = self.config()?.place(id)?.clone();
        require_on(&place)?;
        let (_lock, mut running) = match self.enter(("backup-test", &place.name), job, by)? {
            Entered::New(lock, running) => (lock, running),
            Entered::Same(same) => return Ok(Answered::Same(same)),
        };
        let mut suspect = None;
        let tested = self.open_and_compare(&place).and_then(|opened| {
            self.try_out(&opened, &mut running, &mut suspect)
                .map_err(|failure| self.or_away(&opened, failure))
        });
        self.keep_result(id, &tested, suspect)?;
        running.end(
            tested.as_ref().err().map(|failure| failure.reason),
            self.now(),
        )?;
        match tested {
            Err(failure) if failure.reason != Reason::NoSpace => Err(failure),
            _ => self.one(id).map(Answered::Done),
        }
    }

    fn keep_result(
        &self,
        id: Uuid,
        tested: &Result<Vec<TestedThing>, Failure>,
        suspect: Option<Suspect>,
    ) -> Result<(), Failure> {
        let at = (self.clock)().now;
        let result = match tested {
            Ok(things) => {
                // What came back in this test has one time, which is before its end.
                let latest = things.iter().map(|thing| thing.at).max().flatten();
                let whole =
                    |thing: &TestedThing| thing.result == HowTested::Whole && thing.at == latest;
                if things.iter().all(whole) {
                    TestState::FilesChecked
                } else {
                    TestState::PartlyChecked
                }
            }
            Err(failure) => match failure.reason {
                Reason::NoSpace => TestState::NoSpace,
                // These say nothing about the copies.
                Reason::TargetAway | Reason::Cancelled | Reason::Busy => return Ok(()),
                _ => TestState::Failed,
            },
        };
        self.remember(id, |known| {
            if tested.is_ok() {
                // It began with what failed before.
                known.test_failed = false;
                known.suspect = None;
            } else if result == TestState::Failed {
                known.test_failed = true;
                known.suspect = suspect.or(known.suspect.take());
            }
            let things = tested.as_ref().ok().cloned();
            let before = known.test.take().map(|test| test.things);
            known.test = Some(Tested {
                at: Some(at),
                result,
                things: things.or(before).unwrap_or_default(),
            });
        })
    }

    fn try_out(
        &self,
        opened: &Opened<'_>,
        running: &mut Running,
        suspect: &mut Option<Suspect>,
    ) -> Result<Vec<TestedThing>, Failure> {
        running.step("restoring", self.now())?;
        let copies = opened.repository(self.engine).copies(None)?;
        let known = self.known(opened.id)?;
        let before = known.test.map(|test| test.things);
        let turns = turns(&copies, &before.unwrap_or_default());
        if turns.iter().all(|turn| turn.copy.is_none()) {
            return Err(Failure::new(
                Reason::CheckFailed,
                "There is no complete copy to test.",
            ));
        }
        let beside = self
            .paths
            .restores()
            .join(format!("{}{UNFINISHED}", running.id()));
        durable::folder(&beside)?;
        let result = self.watched(running, |running, stop| {
            let repository = self.engine.at(&opened.place, stop);
            if let Some(before) = &known.suspect {
                let (all, into) = ((&repository, copies.as_slice()), beside.join("again"));
                look_again(all, (before, self.room()?), &into, running)?;
            }
            let mut trial = Trial {
                repository: &repository,
                beside: &beside,
                running,
                suspect,
            };
            let things = self.each_turn(turns, &mut trial)?;
            trial.running.step("checking", self.now())?;
            let part = (self.clock)().now.month();
            let checked = repository.check((part, TWELFTHS));
            checked.inspect_err(|_| *trial.suspect = Some(Suspect::Part(part)))?;
            Ok(things)
        });
        let _ = fs::remove_dir_all(&beside);
        result
    }

    fn each_turn(
        &self,
        turns: Vec<Turn<'_>>,
        trial: &mut Trial<'_>,
    ) -> Result<Vec<TestedThing>, Failure> {
        let now = (self.clock)().now.timestamp();
        let mut shares = Shares::new(turns.iter().filter_map(|turn| Some(turn.copy?.bytes)));
        let mut reached = false;
        let mut things = Vec::new();
        for turn in turns {
            let mut back = None;
            if let Some(copy) = turn.copy {
                back = trial.come_back(copy, shares.next(self.room()?))?;
            }
            if let Some((_, restored)) = back {
                shares.took(restored.bytes);
                reached = true;
            }
            things.push(result(turn, back, now));
        }
        things.sort_by(|one, other| one.thing.cmp(&other.thing));
        reached.then_some(things).ok_or(Reason::NoSpace.into())
    }
}

impl Trial<'_> {
    /// Restores a copy or a sample of it. `None` when nothing of it fits.
    fn come_back(
        &mut self,
        copy: &StoredCopy,
        limits: Limits,
    ) -> Result<Option<(HowTested, Restored)>, Failure> {
        let folder = top_of(copy).unwrap_or_default();
        let (mut all, mut sample) = (Measured::default(), Sample::new(limits));
        self.repository.each((&copy.copy, &folder), &mut |entry| {
            all.add(&entry);
            sample.offer(&entry);
        })?;
        let (how, only, Restored { files, bytes }) = if all.bytes <= limits.most {
            let (files, bytes) = (all.files, all.bytes);
            (HowTested::Whole, Vec::new(), Restored { files, bytes })
        } else {
            let (only, expected) = sample.taken(&folder);
            if only.is_empty() {
                return Ok(None);
            }
            (HowTested::Sample, only, expected)
        };
        if let Some(path) = people_of(copy) {
            // Their keys must not reach the drive, so this part is only read.
            read_people(self.repository, copy, &path)?;
        }
        let files = SomeFiles {
            copy: copy.copy.clone(),
            folder,
            only,
            files,
            bytes,
        };
        let into = self.beside.join(copy.copy.to_string());
        let back = bring_back((self.repository, &files), &into, self.running);
        if back.is_err() {
            *self.suspect = Some(Suspect::Files(files));
        }
        back.map(|restored| Some((how, restored)))
    }
}

pub(in crate::work) fn untested(thing: &TestedThing) -> bool {
    thing.result == HowTested::NotTested
}

fn result(turn: Turn<'_>, back: Option<(HowTested, Restored)>, now: i64) -> TestedThing {
    if let Some((result, restored)) = back {
        return TestedThing {
            thing: turn.thing,
            result,
            at: Some(now),
            files: restored.files,
            bytes: restored.bytes,
        };
    }
    let at = turn.last.as_ref().and_then(|last| last.at);
    let recent = at.is_some_and(|at| now - at <= DUE);
    turn.last.filter(|_| recent).unwrap_or(TestedThing {
        thing: turn.thing,
        result: HowTested::NotTested,
        at,
        files: 0,
        bytes: 0,
    })
}

/// Each thing with copies, the longest untested first and then the smallest.
fn turns<'a>(copies: &'a [StoredCopy], before: &[TestedThing]) -> Vec<Turn<'a>> {
    let mut turns: Vec<Turn<'a>> = Vec::new();
    for copy in copies.iter().rev() {
        let Some(thing) = thing_of(copy) else {
            continue;
        };
        let complete = Some(copy).filter(|copy| has(copy, Mark::Complete));
        if let Some(turn) = turns.iter_mut().find(|turn| turn.thing == thing) {
            turn.copy = turn.copy.or(complete);
        } else {
            let last = before.iter().find(|last| last.thing == thing).cloned();
            turns.push(Turn {
                thing,
                copy: complete,
                last,
            });
        }
    }
    turns.sort_by_key(|turn| {
        let at = turn.last.as_ref().and_then(|last| last.at);
        (at, turn.copy.and_then(|copy| copy.bytes))
    });
    turns
}

#[cfg(test)]
mod tests;
