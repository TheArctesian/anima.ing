//! Copy one thing, or all that is due, to a place.
mod stage;

use std::time::Duration;

use anima_os_jobs::StartedBy;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Answered, Backup, RunAsk,
    config::Chosen,
    places::Opened,
    running::{Begun, Entered, Running},
    sources::{Source, sources},
};
use crate::{
    answer::{Run, Runs},
    durable,
    failure::{Failure, Reason},
    restic::{Copied, CopySource, Mark},
    schedule::{Due, Schedule},
    state::{AtPlace, History},
    thing::Thing,
};

pub(super) use stage::FILES;

const HOUR: Duration = Duration::from_secs(3600);
/// The copy that runs now, for the status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Copying {
    pub job: Uuid,
    pub place: Uuid,
    pub thing: Thing,
}

impl Backup<'_> {
    /// Copies one thing now, because a person asked.
    ///
    /// # Errors
    /// No complete copy was stored. An incomplete one is kept too.
    pub fn run(&self, ask: &RunAsk) -> Result<Answered<Runs>, Failure> {
        let place = self.config()?.place(ask.place)?.clone();
        require_on(&place)?;
        let source = self.source_of(&ask.thing)?;
        let (_lock, mut running) =
            match self.enter(("backup", &source.name), ask.job, StartedBy::Person)? {
                Entered::New(lock, running) => (lock, running),
                Entered::Same(same) => return Ok(Answered::Same(same)),
            };
        let opened = match self.open(&place) {
            Ok(opened) => opened,
            Err(failure) => {
                self.missed((place.id, &source), &failure)?;
                running.end(Some(failure.reason), self.now())?;
                return Err(failure);
            }
        };
        let (run, failure) = self.copy_to((&opened, &source), &mut running, &[Mark::Asked])?;
        running.end(run.reason, self.now())?;
        match failure {
            Some(failure) => Err(failure),
            None => Ok(Answered::Done(Runs { runs: vec![run] })),
        }
    }

    /// Copies each thing of this server now, one after the other, as one job. A thing that fails
    /// does not hold back the next one: its reason is in the answer, and the job ends as failed.
    ///
    /// # Errors
    /// The place is away or not ready, or a person cancelled the job.
    pub fn run_all(&self, place: Uuid, job: Option<Uuid>) -> Result<Answered<Runs>, Failure> {
        let place = self.config()?.place(place)?.clone();
        require_on(&place)?;
        let (_lock, mut running) =
            match self.enter(("backup", &place.name), job, StartedBy::Person)? {
                Entered::New(lock, running) => (lock, running),
                Entered::Same(same) => return Ok(Answered::Same(same)),
            };
        let result = self.each(&place, &mut running);
        let reason = match &result {
            Ok(runs) => worst(runs),
            Err(failure) => Some(failure.reason),
        };
        running.end(reason, self.now())?;
        result.map(|runs| Answered::Done(Runs { runs }))
    }

    fn each(&self, place: &Chosen, running: &mut Running) -> Result<Vec<Run>, Failure> {
        let all = sources(&self.shared.list()?)?;
        let opened = self.open(place).or_else(|failure| {
            for source in &all {
                self.missed((place.id, source), &failure)?;
            }
            Err(failure)
        })?;
        running.count_things(all.len(), self.now())?;
        let mut runs = Vec::new();
        for source in &all {
            if running.cancelled() {
                return Err(Reason::Cancelled.into());
            }
            let (run, failure) = self.copy_to((&opened, source), running, &[Mark::Asked])?;
            if let Some(failure) = failure
                && failure.reason == Reason::Cancelled
            {
                return Err(failure);
            }
            runs.push(run);
            running.thing_done();
        }
        Ok(runs)
    }

    /// Copies everything that is due, and then cleans up the places where that is due.
    ///
    /// # Errors
    /// The records cannot be read. A copy that fails is in the answer.
    pub fn run_due(&self) -> Result<Runs, Failure> {
        let mut runs = Vec::new();
        let _lock = match self.lock() {
            // The next call, 15 minutes later, asks again.
            Err(failure) if failure.reason == Reason::Busy => return Ok(Runs { runs }),
            lock => lock?,
        };
        self.recover_now()?;
        let mut state = self.state()?;
        state.apps = self.host.apps();
        state.drop_future((self.clock)());
        state.write(&self.paths.record())?;
        let config = self.config()?;
        let (folders, schedule) = (self.shared.list()?, self.schedule()?);
        for place in config.places.iter().filter(|place| place.copies_are_on()) {
            let known = self.known(place.id)?;
            let mut due: Vec<_> = sources(&folders)?
                .into_iter()
                .filter(|source| self.is_due(&schedule, (&known, source)))
                .collect();
            // The oldest copy first, so that a long one cannot hold back the rest each night.
            due.sort_by_key(|source| {
                known
                    .things
                    .get(&source.thing)
                    .and_then(|thing| thing.copied)
            });
            if !due.is_empty() {
                self.run_these((place, &due), &mut runs)?;
            }
            self.clean_when_due(place)?;
        }
        Ok(Runs { runs })
    }

    fn run_these(
        &self,
        (place, due): (&Chosen, &[Source]),
        runs: &mut Vec<Run>,
    ) -> Result<(), Failure> {
        let opened = match self.open(place) {
            Ok(opened) => opened,
            Err(failure) => {
                for source in due {
                    self.missed((place.id, source), &failure)?;
                    runs.push(not_done((place.id, source), None, failure.reason));
                }
                return Ok(());
            }
        };
        for source in due {
            let Begun::New(mut running) =
                self.begin(("backup", &source.name), None, StartedBy::Schedule)?
            else {
                continue;
            };
            let (run, _) = self.copy_to((&opened, source), &mut running, &[])?;
            running.end(run.reason, self.now())?;
            runs.push(run);
        }
        Ok(())
    }

    fn is_due(&self, schedule: &Schedule, (known, source): (&AtPlace, &Source)) -> bool {
        let history = known.things.get(&source.thing).cloned().unwrap_or_default();
        schedule.due((self.clock)(), &history) == Due::Now
    }

    pub(super) fn known(&self, place: Uuid) -> Result<AtPlace, Failure> {
        Ok(self.state()?.at(place, (self.clock)()))
    }

    fn turn(&self) -> Result<(DateTime<Utc>, DateTime<Utc>), Failure> {
        let now = (self.clock)().now;
        Ok((self.schedule()?.turn(now), now))
    }

    fn missed(&self, (place, source): (Uuid, &Source), failure: &Failure) -> Result<(), Failure> {
        let moments = self.turn()?;
        self.remember(place, |known| {
            let history = known.things.entry(source.thing.clone()).or_default();
            history.record(moments, &Err(failure.clone()));
        })
    }

    /// Makes one copy. An outer error means that the records could not be kept.
    fn copy_to(
        &self,
        (opened, source): (&Opened<'_>, &Source),
        running: &mut Running,
        marks: &[Mark],
    ) -> Result<(Run, Option<Failure>), Failure> {
        let (job, moments) = (running.id(), self.turn()?);
        let before = self.known(opened.id)?.things.remove(&source.thing);
        let before = before.unwrap_or_default();
        self.remember(opened.id, |known| {
            known
                .names
                .insert(source.thing.clone(), source.name.clone());
            let history = known.things.entry(source.thing.clone()).or_default();
            history.begin(moments);
        })?;
        let now = Copying {
            job,
            place: opened.id,
            thing: source.thing.clone(),
        };
        durable::write(&self.paths.copying(), &Some(now))?;
        let result = self.stored(running, (opened, source), (&before, marks));
        let (turn, _) = moments;
        let end = (self.clock)().now;
        self.remember(opened.id, |known| {
            let changed = |copied: &Copied| before.changed_a_lot(copied);
            known.held |= source.folder.is_some() && result.as_ref().is_ok_and(changed);
            let history = known.things.entry(source.thing.clone()).or_default();
            history.record((turn, end), &result);
        })?;
        self.answered(opened).or_else(|failure| match &result {
            // The drive can be gone. Then the result says so already.
            Err(_) => Ok(()),
            Ok(_) => Err(failure),
        })?;
        let failure = match &result {
            Ok(copied) if copied.complete => None,
            Ok(_) => Some(Failure::new(
                Reason::Incomplete,
                "The copy is stored, but some files are missing from it.",
            )),
            Err(failure) => Some(failure.clone()),
        };
        let reason = failure.as_ref().map(|failure| failure.reason);
        let run = match result {
            Err(failure) => not_done((opened.id, source), Some(job), failure.reason),
            Ok(copied) => Run {
                job: Some(job),
                thing: source.thing.clone(),
                place: opened.id,
                copy: Some(copied.copy),
                files: Some(copied.files),
                bytes: Some(copied.bytes),
                added_bytes: Some(copied.added),
                reason,
            },
        };
        Ok((run, failure))
    }

    fn stored(
        &self,
        running: &mut Running,
        (opened, source): (&Opened<'_>, &Source),
        (before, marks): (&History, &[Mark]),
    ) -> Result<Copied, Failure> {
        self.room_to_start()?;
        running.step("preparing", self.now())?;
        let staged = self.stage(source);
        let result = staged.as_ref().map_err(Clone::clone).and_then(|staged| {
            running.step("copying", self.now())?;
            let hours = if before.copied.is_none() { 24 } else { 4 };
            let parts = CopySource {
                manifest: &staged.manifest,
                manifest_file: &staged.folder.join("manifest.json"),
                server: &self.server_name(),
                paths: &[staged.folder.join(FILES)],
                limit: HOUR * hours,
            };
            self.watched(running, |running, stop| {
                let repository = self.engine.at(&opened.place, stop);
                let mut copied = repository.copy(&parts, &mut |step| running.show(step))?;
                if copied.complete {
                    let marks: Vec<_> = marks.iter().copied().chain([Mark::Complete]).collect();
                    copied.copy = repository.mark(&copied.copy, &marks)?;
                }
                Ok(copied)
            })
        });
        self.unstage(source)?;
        // A drive that was pulled out gives errors of many kinds.
        result.map_err(|failure| self.or_away(opened, failure))
    }
}

/// A copy that was not stored counts more than one that misses some files.
fn worst(runs: &[Run]) -> Option<Reason> {
    let reasons = || runs.iter().filter_map(|run| run.reason);
    let lost = reasons().find(|reason| *reason != Reason::Incomplete);
    lost.or_else(|| reasons().next())
}

pub(super) fn require_on(place: &Chosen) -> Result<(), Failure> {
    if place.copies_are_on() {
        return Ok(());
    }
    Err(Failure::new(
        Reason::NeedsPerson,
        "Copies to this place are off until its recovery key is typed back.",
    ))
}

fn not_done((place, source): (Uuid, &Source), job: Option<Uuid>, reason: Reason) -> Run {
    Run {
        job,
        thing: source.thing.clone(),
        place,
        copy: None,
        files: None,
        bytes: None,
        added_bytes: None,
        reason: Some(reason),
    }
}
