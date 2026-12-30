//! What must hold after each step, from what is really on the drive.
use std::collections::{BTreeMap, BTreeSet};

use anima_os_backup::{
    Failure, Reason,
    answer::{Health, KeyState, Status, TestState},
};
use anima_os_jobs::{Journal, Name, Record};
use chrono::{DateTime, TimeDelta, Utc};

use super::{
    super::world::World,
    store::{Store, Stored},
};

/// Two missed nights, as in the status.
const LATE: TimeDelta = TimeDelta::hours(54);
/// A month and a half.
const UNTESTED: TimeDelta = TimeDelta::days(45);
/// Of a thing, more than 30 days old: days, weeks, months and asked ones, for the complete copies
/// and for the incomplete ones that are newer.
const OLD_COPIES: usize = 2 * (7 + 4 + 6 + 3);

/// The largest numbers of the year.
#[derive(Debug, Default)]
pub struct Most {
    pub open_jobs: usize,
    pub copies: usize,
    pub ok: u32,
    pub other: u32,
}

#[derive(Debug, Default)]
pub struct Truth {
    /// The time of the newest copy of each thing, and of the newest complete one.
    newest: BTreeMap<(String, bool), DateTime<Utc>>,
    /// The real time of the last test that passed, whatever the clock said.
    passed: Option<DateTime<Utc>>,
    first_ok: Option<DateTime<Utc>>,
    /// The last test did not pass.
    failed: bool,
    /// Damage that a test met. It counts for as long as it is there.
    met: BTreeSet<u64>,
    /// Another server changed the keys, and no copy could tell since then.
    unseen: bool,
    /// The real time and the thing of each copy.
    copies: BTreeSet<(DateTime<Utc>, String)>,
    pub most: Most,
}

impl Truth {
    pub fn keys_changed(&mut self) {
        self.unseen = true;
    }

    pub fn keys_compared(&mut self) {
        self.unseen = false;
    }

    /// Nothing goes while the clock is not set, and later nothing of the last 30 days.
    fn young_stay(&mut self, store: &Store, (now, right): (DateTime<Utc>, bool)) {
        let copies = store.copies.iter();
        let there: BTreeSet<_> = copies
            .map(|copy| (copy.made, copy.tags[0].clone()))
            .collect();
        for gone in self.copies.difference(&there) {
            assert!(right, "{gone:?} went while the clock was not set");
            assert!(now - gone.0 >= TimeDelta::days(30), "{gone:?} was young");
        }
        self.copies = there;
    }

    fn key_is_true(&self, store: &Store, status: &Status) {
        let place = &status.places[0];
        let good = matches!(
            place.recovery_key.state,
            KeyState::Checked | KeyState::AskAgain
        );
        assert!(
            self.unseen || !good || store.opens_for_the_person(),
            "a lost key is called good"
        );
        assert!(good || status.state != Health::Ok, "ok without a key");
    }

    pub fn look(&mut self, store: &Store, (world, right): (&World, bool)) {
        self.newest_stay(store);
        self.young_stay(store, (world.now(), right));
        self.jobs(world);
        self.met.retain(|id| store.damaged.contains(id));
        let status = world.with(|backup| backup.status()).unwrap();
        let Some(place) = status.places.first() else {
            return;
        };
        let now = world.now();
        self.key_is_true(store, &status);
        for thing in store.copies.iter().map(|copy| &copy.tags[0]) {
            let of = store.copies.iter().filter(|copy| copy.tags[0] == *thing);
            self.most.copies = self.most.copies.max(of.clone().count());
            let old = of.filter(|copy| now - copy.time > TimeDelta::days(30));
            if place.cleanup.last_at == Some(now.timestamp()) {
                assert!(old.count() <= OLD_COPIES, "{thing} has too many copies");
            }
        }
        if right {
            self.status_is_true(store, &status, now);
        }
    }

    fn newest_stay(&mut self, store: &Store) {
        let mut there: BTreeMap<(String, bool), DateTime<Utc>> = BTreeMap::new();
        for copy in &store.copies {
            for complete in [false, true] {
                if !complete || copy.has("complete") {
                    let newest = there.entry((copy.tags[0].clone(), complete)).or_default();
                    *newest = copy.time.max(*newest);
                }
            }
        }
        for (thing, at) in &self.newest {
            assert!(there.get(thing) >= Some(at), "{thing:?} of {at} is gone");
        }
        self.newest = there;
    }

    fn jobs(&mut self, world: &World) {
        let journal = Journal::open(&world.paths.jobs, Name::try_from("backup").unwrap()).unwrap();
        let jobs = journal.list().unwrap();
        assert!(jobs.len() <= 128 + 256, "{} jobs", jobs.len());
        let open: Vec<_> = jobs.iter().filter(|job| job.active()).collect();
        let work = |job: &&Record| (job.kind.to_string(), job.subject.as_str().to_owned());
        let works: BTreeSet<_> = open.iter().map(work).collect();
        assert_eq!(works.len(), open.len(), "one open job for each work");
        self.most.open_jobs = self.most.open_jobs.max(open.len());
    }

    /// The status may say less than `ok` for a while longer than needed, but never `ok` too soon.
    fn status_is_true(&mut self, store: &Store, status: &Status, now: DateTime<Utc>) {
        if status.state != Health::Ok {
            self.most.other += 1;
            return;
        }
        self.most.ok += 1;
        for row in &status.things {
            let thing = row.thing.to_string();
            let good =
                |copy: &&Stored| copy.tags[0] == thing && copy.has("complete") && copy.time <= now;
            let newest = store.copies.iter().filter(good).map(|copy| copy.time).max();
            assert!(
                newest.is_some_and(|at| now - at <= LATE),
                "ok, but the newest copy of {thing} is of {newest:?}"
            );
        }
        let since = self.passed.or(self.first_ok);
        self.first_ok = self.first_ok.or(Some(now));
        assert!(
            since.is_none_or(|at| now - at <= UNTESTED),
            "{now}: ok, but the last test is of {since:?}: {:?}",
            status.places
        );
        assert!(
            !self.failed,
            "ok, but the last test failed: {:?}",
            status.places
        );
        assert!(
            self.met.is_empty(),
            "ok, but damage that a test found is still there"
        );
    }

    /// Learns the result of a test that may have been due, from the damage that was there. `None`
    /// is a power loss, which can come before or after the result was kept.
    pub fn tested(
        &mut self,
        result: Option<&Result<(), Failure>>,
        (status, before): (&Status, &Store),
        (began, now, wrong): (DateTime<Utc>, DateTime<Utc>, TimeDelta),
    ) {
        if let Some(Err(failure)) = result {
            self.not_passed(failure, before);
            return;
        }
        let test = &status.places[0].test;
        let during = began.timestamp()..=now.timestamp();
        if test.at.is_some_and(|at| during.contains(&at)) {
            self.failed = !matches!(
                test.state,
                TestState::FilesChecked | TestState::PartlyChecked
            );
            if !self.failed {
                self.passed = Some(now - wrong);
            }
        }
    }

    fn not_passed(&mut self, failure: &Failure, before: &Store) {
        let reason = failure.reason;
        // These say nothing about the copies.
        self.failed |= !matches!(
            reason,
            Reason::TargetAway | Reason::Busy | Reason::NeedsPerson
        );
        let complete = before.copies.iter().any(|copy| copy.has("complete"));
        if complete && matches!(reason, Reason::CheckFailed | Reason::Incomplete) {
            self.met.extend(&before.damaged);
        }
    }
}
