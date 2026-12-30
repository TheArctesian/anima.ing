//! How the copies are. A page asks this every few seconds, so it reads only records: it does not
//! touch a drive, start restic or take a lock.
use anima_os_jobs::State as JobState;
use chrono_tz::Tz;
use uuid::Uuid;

use super::{
    Backup, SharedFolder,
    config::Chosen,
    copying::Copying,
    first_line,
    places::{MONTH, key_is_changed, next_test},
    sources::{Source, not_covered, sources},
    upkeep::untested,
};
use crate::{
    answer::{BroughtBack, Health, Nightly, Status, TestState, ThingRow},
    durable,
    failure::{Failure, Reason},
    schedule::{Clock, Due, Schedule, Wait},
    state::{AtPlace, History},
};

const HOUR: i64 = 3600;
/// Two missed nights.
const LATE: i64 = 48 * HOUR + 6 * HOUR;
/// A drive that is away for longer than this is no longer a normal thing.
const AWAY: i64 = 7 * 24 * HOUR;

impl Backup<'_> {
    /// # Errors
    /// The records or the shared folders cannot be read.
    pub fn status(&self) -> Result<Status, Failure> {
        let (config, state) = (self.config()?, self.state()?);
        let folders = self.shared.list()?;
        let sources = sources(&folders)?;
        let schedule = self.schedule()?;
        let running = self.running_copy();
        let clock = (self.clock)();
        let mut things = Vec::new();
        for place in config.places.iter().filter(|place| place.copies_are_on()) {
            let known = state.at(place.id, clock);
            things.extend(sources.iter().map(|source| {
                let history = known.things.get(&source.thing).cloned().unwrap_or_default();
                let this = |now: &&Copying| now.place == place.id && now.thing == source.thing;
                let job = running.as_ref().filter(this).map(|now| now.job);
                let due = schedule.due(clock, &history);
                row(source, (place, &history, job), (due, clock)).judged(
                    place,
                    due,
                    clock.now.timestamp(),
                )
            }));
        }
        let overall = self.overall(&things, &config.places);
        if things.is_empty() {
            things.extend(sources.iter().map(not_set_up));
        }
        Ok(Status {
            state: overall,
            schedule: Nightly {
                at: config.at.format("%H:%M").to_string(),
                time_zone: schedule.time_zone.name().into(),
                next_at: things.iter().filter_map(|thing| thing.next_at).min(),
            },
            places: config
                .places
                .iter()
                .map(|place| self.view(place, &state))
                .collect(),
            things,
            restored: still_here(state.restored, &folders),
            not_covered: not_covered(&folders, state.apps),
        })
    }

    pub(super) fn schedule(&self) -> Result<Schedule, Failure> {
        let zone = first_line(&self.paths.time_zone);
        Ok(Schedule {
            // The system uses UTC too, until it knows its zone.
            time_zone: zone.and_then(|name| name.parse().ok()).unwrap_or(Tz::UTC),
            at: self.config()?.at,
            stops: false,
        })
    }

    fn overall(&self, things: &[ThingRow], places: &[Chosen]) -> Health {
        let Some(worst) = things.iter().map(|thing| thing.state).min() else {
            return Health::NotSetUp;
        };
        let now = self.now();
        let untested = |place: &Chosen| {
            let known = self.known(place.id).unwrap_or_default();
            no_good_test(&known, now)
        };
        let changed = |place: &Chosen| {
            let known = self.known(place.id).unwrap_or_default();
            key_is_changed(place, &known)
        };
        let on = places.iter().filter(|place| place.copies_are_on());
        if on.clone().any(changed) {
            worst.min(Health::NeedsPerson)
        } else if on.clone().any(untested) {
            worst.min(Health::NotTested)
        } else {
            worst
        }
    }

    fn running_copy(&self) -> Option<Copying> {
        let now: Option<Copying> = durable::read(&self.paths.copying()).ok()?;
        now.filter(|now| {
            let job = self.journal().ok().and_then(|all| all.get(now.job).ok());
            job.is_some_and(|job| job.state == JobState::Running)
        })
    }
}

/// A test that failed, or a thing without one for much longer than a month.
fn no_good_test(known: &AtPlace, now: i64) -> bool {
    let bad = known.test.as_ref().is_some_and(|test| {
        !matches!(
            test.result,
            TestState::FilesChecked | TestState::PartlyChecked
        ) || test.at.is_none()
            || test.things.iter().any(untested)
    });
    bad || next_test(known).is_some_and(|due| now - due > MONTH / 2)
}

/// The restores whose files a person did not erase, with the names that the folders have now.
fn still_here(restored: Vec<BroughtBack>, folders: &[SharedFolder]) -> Vec<BroughtBack> {
    let here = restored.into_iter().filter_map(|mut back| {
        let Some(id) = back.folder else {
            return back.path.exists().then_some(back);
        };
        let folder = folders
            .iter()
            .find(|folder| folder.id == id && folder.removed.is_none())?;
        back.name = Some(folder.name.clone());
        back.path.clone_from(&folder.path);
        Some(back)
    });
    here.collect()
}

fn next_try(due: Due, clock: Clock) -> Option<i64> {
    match due {
        Due::Now => Some(clock.now.timestamp()),
        Due::Wait(Wait::Clock) => None,
        Due::Wait(Wait::Until(at) | Wait::Again(at) | Wait::Missed(at) | Wait::Night(at)) => {
            Some(at.timestamp())
        }
    }
}

fn row(
    source: &Source,
    (place, history, job): (&Chosen, &History, Option<Uuid>),
    (due, clock): (Due, Clock),
) -> ThingRow {
    ThingRow {
        thing: source.thing.clone(),
        name: source.name.clone(),
        place: Some(place.id),
        state: Health::Ok,
        copied_at: history.copied.map(|at| at.timestamp()),
        copy: history.copy.clone(),
        next_at: next_try(due, clock),
        reason: if due == Due::Wait(Wait::Clock) {
            Some(Reason::ClockBehind)
        } else {
            history.failure
        },
        job,
    }
}

fn not_set_up(source: &Source) -> ThingRow {
    ThingRow {
        thing: source.thing.clone(),
        name: source.name.clone(),
        place: None,
        state: Health::NotSetUp,
        copied_at: None,
        copy: None,
        next_at: None,
        reason: None,
        job: None,
    }
}

impl ThingRow {
    fn judged(mut self, place: &Chosen, due: Due, now: i64) -> Self {
        // A thing with no copy counts from the moment that copies were possible.
        let since = self.copied_at.or(place.key_checked_at).unwrap_or(now);
        let age = now - since;
        let current = matches!(due, Due::Wait(Wait::Until(_)));
        self.state = match self.reason {
            _ if self.job.is_some() => Health::Running,
            Some(Reason::NeedsPerson | Reason::KeyRefused) => Health::NeedsPerson,
            Some(Reason::Incomplete) => Health::Incomplete,
            Some(Reason::TargetAway) if age > AWAY => Health::Late,
            Some(Reason::TargetAway) => Health::TargetAway,
            // Another program, or what one left, kept a copy from being made.
            Some(Reason::Busy) if !current => Health::Failed,
            None | Some(Reason::Cancelled | Reason::Busy) => match self.copied_at {
                _ if age > LATE => Health::Late,
                None => Health::Waiting,
                Some(_) => Health::Ok,
            },
            Some(_) => Health::Failed,
        };
        self
    }
}

#[cfg(test)]
mod tests;
