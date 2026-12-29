//! A server on which everything goes wrong now and then, by chance. The seed of a run that fails is
//! in its message. A whole year takes minutes, so without `ANIMA_TEST_YEARS` it is two months.
mod events;
pub mod stand_in;
pub mod store;
mod truth;

use std::{
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    path::PathBuf,
    sync::atomic::Ordering,
};

use anima_os_backup::{
    answer::{Health, KeyState},
    work::{Answered, Backup, RestoreAsk, Shared as _},
};
use chrono::{DateTime, TimeDelta, TimeZone as _, Utc};
use uuid::Uuid;

use super::world::{BLUE, GIB, POWER_LOST, World};
use stand_in::BEHAVIOUR;
use store::{Store, Stored, plan};
use truth::Truth;

/// A small generator, so that a seed always gives the same year.
struct Chance(u64);

impl Chance {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }

    fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    fn days(&mut self, limit: u64) -> TimeDelta {
        TimeDelta::days(i64::try_from(self.below(limit)).unwrap())
    }
}

struct Year {
    world: World,
    chance: Chance,
    place: Uuid,
    /// How wrong the clock of the server is.
    wrong: TimeDelta,
    truth: Truth,
}

impl Year {
    fn new(seed: u64) -> Self {
        let world = World::with_program(&std::env::current_exe().unwrap(), BEHAVIOUR);
        let start = Utc.with_ymd_and_hms(2027, 1, 1, 12, 0, 0).unwrap();
        world.later(start - world.now());
        let mut chance = Chance(seed);
        let many = if chance.one_in(6) { 14 } else { 4 };
        for number in 0..=chance.below(many) {
            world.folder(&format!("Folder {number}"), &[("a", "a"), ("b/c", "c")]);
        }
        let (place, _) = world.ready_place();
        Self {
            world,
            chance,
            place,
            wrong: TimeDelta::zero(),
            truth: Truth::default(),
        }
    }

    fn bin(&self) -> PathBuf {
        self.world.root.join("bin")
    }

    fn plugged(&self) -> bool {
        self.world.root.join("by-uuid").join(BLUE).exists()
    }

    fn store_folder(&self) -> PathBuf {
        let drive = if self.plugged() {
            self.world.drive(BLUE)
        } else {
            self.world.root.join("pulled")
        };
        drive.join("anima-backup").join(self.place.to_string())
    }

    fn store(&self) -> Store {
        Store::read(&self.store_folder()).unwrap()
    }

    fn change_store(&self, change: impl FnOnce(&mut Store)) {
        let mut store = self.store();
        change(&mut store);
        store.write(&self.store_folder());
    }

    fn set_clock(&mut self, wrong: TimeDelta) {
        self.world.later(wrong - self.wrong);
        self.wrong = wrong;
        std::fs::write(self.bin().join("wrong"), wrong.num_seconds().to_string()).unwrap();
        self.world
            .clock_set
            .store(wrong.is_zero(), Ordering::Relaxed);
    }

    fn call<T>(&mut self, work: impl FnOnce(Backup<'_>) -> T) -> Option<T> {
        let result = self.start(work);
        self.look();
        result
    }

    /// One start of the program. `None` when the power was lost in it.
    fn start<T>(&self, work: impl FnOnce(Backup<'_>) -> T) -> Option<T> {
        let result = catch_unwind(AssertUnwindSafe(|| self.world.with(work)));
        self.world.power_lost_in.store(0, Ordering::Relaxed);
        self.world.removed_in.store(0, Ordering::Relaxed);
        plan(&self.bin(), None);
        match result {
            Ok(result) => Some(result),
            Err(why) if why.downcast_ref() == Some(&POWER_LOST) => None,
            Err(why) => resume_unwind(why),
        }
    }

    fn a_day(&mut self) {
        // Now and then the server is off for some days, and sometimes for longer than a month.
        let days = if self.chance.one_in(70) {
            self.chance.days(50)
        } else if self.chance.one_in(4) {
            self.chance.days(5)
        } else {
            TimeDelta::zero()
        };
        self.world.later(days + TimeDelta::hours(14));
        self.events();
        for minutes in [0, 16, 31, 553] {
            self.world.later(TimeDelta::minutes(minutes));
            if minutes > 0 && self.chance.one_in(3) {
                continue;
            }
            let trouble = self.trouble();
            let result = self.start(|backup| backup.run_due());
            // It fails only when its records do.
            let runs = result.map(|result| result.unwrap().runs);
            if !trouble && runs.is_some_and(|runs| runs.iter().any(|run| run.copy.is_some())) {
                self.truth.keys_compared();
            }
            self.look();
        }
        self.trouble();
        self.test(false);
        if self.chance.one_in(5) {
            self.new_key();
        }
        if self.chance.one_in(5) {
            self.a_person();
        }
    }

    fn test(&mut self, asked: bool) {
        let place = self.place;
        let before = self.store();
        let began = self.world.now();
        let result = self.start(|backup| {
            if asked {
                backup.test(place, None).map(drop)
            } else {
                backup.test_due()
            }
        });
        let status = self.world.with(|backup| backup.status()).unwrap();
        self.truth.tested(
            result.as_ref(),
            (&status, &before),
            (began, self.world.now(), self.wrong),
        );
        self.look();
    }

    fn a_person(&mut self) {
        let place = self.place;
        match self.chance.below(6) {
            0 => {
                self.trouble();
                self.test(true);
            }
            1 => {
                self.trouble();
                let _ = self.call(|backup| backup.clean(place, None));
            }
            2 => {
                let _ = self.call(|backup| backup.agree(place, None));
            }
            3 => {
                self.trouble();
                let _ = self.call(|backup| backup.run_all(place, None));
            }
            4 if self.plugged() => {
                self.call(|backup| backup.forget_place(place).unwrap());
                self.call(|backup| backup.add_place(BLUE, "Blue drive").unwrap());
            }
            _ => self.restore(),
        }
    }

    /// A person sees that the recovery key must be typed back, and makes a new one.
    fn new_key(&mut self) {
        let place = self.place;
        let status = self.world.with(|backup| backup.status()).unwrap();
        if status.places[0].recovery_key.state == KeyState::Checked || !self.plugged() {
            return;
        }
        self.trouble();
        let made = self.call(|backup| backup.create_key(place));
        if let Some(Ok(made)) = made {
            self.trouble();
            let _ = self.call(|backup| backup.check_key(place, &made.recovery_key));
        }
    }

    /// A restore from a place that is there always works, whatever failed before it.
    fn restore(&mut self) {
        let store = self.store();
        let good = |copy: &&Stored| store.reads(copy) && !copy.has("server");
        let good: Vec<_> = store.copies.iter().filter(good).collect();
        let free = self.world.free.load(Ordering::Relaxed);
        if good.is_empty() || !self.plugged() || free < 10 * GIB {
            return;
        }
        let one = good[usize::try_from(self.chance.below(good.len() as u64)).unwrap()];
        let ask = RestoreAsk {
            copy: one.id.parse().unwrap(),
            thing: one.tags[0].parse().unwrap(),
            path: None,
            job: None,
        };
        let done = self.call(|backup| backup.restore(&ask)).unwrap();
        let Ok(Answered::Done(done)) = done else {
            panic!("a restore from a healthy place: {done:?}");
        };
        let text = std::fs::read_to_string(done.path.join("a")).unwrap();
        assert!(one.files.values().any(|known| *known == text));
        let stuck = self.world.stuck.swap(false, Ordering::Relaxed);
        self.world.erase(done.folder.unwrap().id).unwrap();
        self.world.stuck.store(stuck, Ordering::Relaxed);
    }

    fn look(&mut self) {
        let store = self.store();
        self.truth.look(&store, (&self.world, self.wrong.is_zero()));
    }

    /// A person repairs everything. After that nothing of the year may still be in the way.
    fn ends_well(&mut self) {
        if !self.plugged() {
            self.world.plug_again(BLUE);
        }
        self.world.free.store(100 * GIB, Ordering::Relaxed);
        self.world.nested.store(false, Ordering::Relaxed);
        self.world.stuck.store(false, Ordering::Relaxed);
        self.put_back();
        self.set_clock(TimeDelta::zero());
        self.change_store(|store| store.damaged.clear());
        self.world.later(TimeDelta::hours(25));
        let place = self.place;
        let made = self.call(|backup| backup.create_key(place)).unwrap();
        let key = made.unwrap().recovery_key;
        self.call(|backup| backup.check_key(place, &key).unwrap());
        let runs = self.call(|backup| backup.run_due()).unwrap().unwrap();
        assert!(runs.runs.iter().all(|run| run.reason.is_none()), "{runs:?}");
        assert_eq!(self.world.points(), 0, "a point of a copy stays");
        self.test(true);
        assert_eq!(self.world.state(), Health::Ok);
        self.call(|backup| backup.agree(place, None).unwrap());
        self.restore();
    }
}

fn simulate(seed: u64, days: i64) {
    let mut year = Year::new(seed);
    let start: DateTime<Utc> = year.world.now();
    while year.world.now() - year.wrong - start < TimeDelta::days(days) {
        year.a_day();
    }
    year.ends_well();
    println!("seed {seed}: {:?}", year.truth.most);
}

#[test]
fn a_year_with_failures_by_chance_loses_nothing() {
    let number = |name: &str| std::env::var(name).ok().map(|text| text.parse().unwrap());
    let first: u64 = number("ANIMA_TEST_SEED").unwrap_or(1);
    let years = number("ANIMA_TEST_YEARS");
    for seed in first..first + years.unwrap_or(1) {
        let days = if years.is_some() { 365 } else { 60 };
        if let Err(why) = catch_unwind(|| simulate(seed, days)) {
            eprintln!("The run with ANIMA_TEST_SEED={seed} failed after some of {days} days.");
            resume_unwind(why);
        }
    }
}
