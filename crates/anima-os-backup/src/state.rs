//! What happened to the copies of each thing, kept over a restart. It holds no address and
//! no key, and only the paths of restored files.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    answer::{BroughtBack, HowTested, TestState, TestedThing},
    durable::{self, Version},
    failure::{Failure, Reason},
    restic::Copied,
    schedule::Clock,
    thing::{CopyId, Thing},
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct History {
    /// The time and identifier of the newest complete copy.
    pub copied: Option<DateTime<Utc>>,
    pub copy: Option<CopyId>,
    pub bytes: Option<u64>,
    /// The last start of this turn, and the number of starts that may have stopped the
    /// application. A start that lost its power counts too.
    pub tried: Option<DateTime<Utc>>,
    pub tries: u32,
    /// The first try of this turn that found the place away.
    pub away_since: Option<DateTime<Utc>>,
    pub failure: Option<Reason>,
}

/// Below this, one new file is half of the contents.
const SMALL: u64 = 1024 * 1024;

impl History {
    /// Over half of the contents is new, or over half of the size is gone, as after an attack
    /// that encrypts or deletes files.
    pub(crate) fn changed_a_lot(&self, copied: &Copied) -> bool {
        self.bytes.is_some_and(|before| {
            before.max(copied.bytes) > SMALL
                && (copied.changed > copied.bytes / 2 || copied.bytes < before / 2)
        })
    }

    pub(crate) fn latest(&self) -> Option<DateTime<Utc>> {
        self.copied.max(self.away_since).max(self.tried)
    }

    /// Without the times that are still to come. A clock that is set proves that an earlier one was
    /// wrong; one that is not set can itself be wrong, so then all of them stay.
    pub(crate) fn without_future(mut self, clock: Clock) -> Self {
        let past = |at: &DateTime<Utc>| !clock.set || *at <= clock.now;
        self.copied = self.copied.filter(past);
        self.tried = self.tried.filter(past);
        self.away_since = self.away_since.filter(past);
        self
    }

    /// Records the start of a try. Store it before the work, so that a crash cannot hide it.
    pub fn begin(&mut self, (turn, at): (DateTime<Utc>, DateTime<Utc>)) {
        let same_turn = self.tried.is_some_and(|tried| (turn..=at).contains(&tried));
        self.tries = if same_turn { self.tries } else { 0 }.saturating_add(1);
        self.tried = Some(at);
        self.failure = None;
    }

    /// Records the result of one try in the turn that began at `turn`. An incomplete copy never
    /// becomes the newest good one.
    pub fn record(
        &mut self,
        (turn, at): (DateTime<Utc>, DateTime<Utc>),
        result: &Result<Copied, Failure>,
    ) {
        let reason = match result {
            Ok(copied) if copied.complete => {
                *self = Self {
                    copied: Some(at),
                    copy: Some(copied.copy.clone()),
                    bytes: Some(copied.bytes),
                    ..Self::default()
                };
                return;
            }
            Ok(_) => Reason::Incomplete,
            Err(failure) => failure.reason,
        };
        self.away_since = (reason == Reason::TargetAway).then(|| {
            let same_turn = self.away_since.filter(|since| (turn..=at).contains(since));
            same_turn.unwrap_or(at)
        });
        if reason == Reason::TargetAway {
            // The place is asked first, so nothing was stopped.
            self.tries = self.tries.saturating_sub(1);
        }
        self.failure = Some(reason);
    }
}

/// What is known of one place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AtPlace {
    pub things: BTreeMap<Thing, History>,
    /// The names of the things that were copied here, also of those that are gone now.
    pub names: BTreeMap<Thing, String>,
    /// When the place last answered, and its free space then.
    pub seen: Option<DateTime<Utc>>,
    pub free_bytes: Option<u64>,
    /// The place answered, but its copies did not open.
    pub trouble: Option<Reason>,
    pub test: Option<Tested>,
    pub cleaned: Option<DateTime<Utc>>,
    /// The last start of a cleanup on the schedule.
    pub clean_tried: Option<DateTime<Utc>>,
    /// The contents changed a lot, so no old copy is deleted until a person agrees.
    pub held: bool,
    /// The same after a test that failed, until one passes or a person agrees.
    pub test_failed: bool,
    /// What the failed test must find whole before another one can pass, also when a person agreed.
    pub suspect: Option<Suspect>,
    /// Copies were taken off the list, but the contents that only they used are still there.
    pub prune_pending: bool,
    /// The identifiers of the recovery keys that opened the copies when a copy or a test last
    /// read them. Another server can change them while it has the drive.
    pub keys: Option<BTreeSet<String>>,
    /// The earliest date that a clock which was not set gave to a copy or to the place.
    pub guessed: Option<DateTime<Utc>>,
    /// When it became clear that copies can be younger than their dates. The next cleanup is a
    /// month later, when none of them is new.
    pub misdated: Option<DateTime<Utc>>,
}

impl AtPlace {
    /// Whether this recovery key opens the copies, as far as this server knows.
    pub(crate) fn has_key(&self, key: Option<&String>) -> bool {
        let there = |keys: &BTreeSet<String>| key.is_some_and(|key| keys.contains(key));
        self.keys.as_ref().is_none_or(there)
    }

    /// Records that a copy or the place gets its date, for a clock that can be wrong.
    pub(crate) fn dates_with(&mut self, clock: Clock) {
        if !clock.set {
            self.guessed = Some(self.guessed.map_or(clock.now, |at| at.min(clock.now)));
        }
    }

    /// Without the times that are still to come, as [`History::without_future`].
    pub(crate) fn without_future(mut self, clock: Clock) -> Self {
        let past = |at: &DateTime<Utc>| !clock.set || *at <= clock.now;
        self.seen = self.seen.filter(past);
        self.cleaned = self.cleaned.filter(past);
        self.clean_tried = self.clean_tried.filter(past);
        self.misdated = self.misdated.filter(past);
        // A clock that was right, or a little slow, gives no copy a wrong age.
        if clock.set
            && let Some(first) = self.guessed.take()
            && clock.now - first > TimeDelta::days(1)
        {
            self.misdated = Some(clock.now);
        }
        if let Some(test) = &mut self.test {
            test.forget_after(clock);
        }
        for history in self.things.values_mut() {
            *history = std::mem::take(history).without_future(clock);
        }
        self
    }
}

/// Contents that did not pass a test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Suspect {
    Files(SomeFiles),
    /// One twelfth of all contents at the place.
    Part(u32),
}

/// Files of a copy, and what a restore of them must leave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SomeFiles {
    pub copy: CopyId,
    pub folder: String,
    /// Paths below the folder. With none, everything in it.
    pub only: Vec<String>,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tested {
    /// Unknown when a wrong clock gave it. The next test is then due.
    pub at: Option<DateTime<Utc>>,
    pub result: TestState,
    pub things: Vec<TestedThing>,
}

impl Tested {
    /// The result of a test counts, but not a time that is still to come.
    fn forget_after(&mut self, clock: Clock) {
        let past = |at: i64| !clock.set || at <= clock.now.timestamp();
        self.at = self.at.filter(|at| past(at.timestamp()));
        for thing in &mut self.things {
            if !thing.at.is_none_or(past) {
                thing.at = None;
                thing.result = HowTested::NotTested;
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    version: Version,
    pub places: BTreeMap<Uuid, AtPlace>,
    /// The applications of this server when it last looked, so that a status need not ask.
    pub apps: Option<Vec<String>>,
    /// Newest first.
    pub restored: Vec<BroughtBack>,
}

impl State {
    /// What is known of a place, without times that are still to come.
    pub(crate) fn at(&self, place: Uuid, clock: Clock) -> AtPlace {
        let known = self.places.get(&place).cloned().unwrap_or_default();
        known.without_future(clock)
    }

    /// Forgets the times that are still to come, so that they do not look right when they are past.
    pub(crate) fn drop_future(&mut self, clock: Clock) {
        for known in self.places.values_mut() {
            *known = std::mem::take(known).without_future(clock);
        }
    }

    /// # Errors
    /// The file is damaged or newer than this program.
    pub fn read(path: &Path) -> Result<Self, Failure> {
        durable::read(path)
    }

    /// # Errors
    /// The file cannot be written. The old one is then unchanged.
    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        durable::write(path, self)
    }
}

#[cfg(test)]
mod tests;
