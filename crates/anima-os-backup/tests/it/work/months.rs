//! What must stay true over months of failures, with the stand-in for restic.
use std::{fs, sync::atomic::Ordering};

use anima_os_backup::{
    Reason,
    answer::{CleanupState, Health, HeldBy, HowTested, Place, TestState},
    work::AdoptAsk,
};
use anima_os_jobs::{Journal, Name};
use chrono::TimeDelta;
use uuid::Uuid;

use super::{
    restoring::restore,
    world::{BLUE, GIB, World},
    year::{
        stand_in::BEHAVIOUR,
        store::{Store, contents},
    },
};

/// A server with the stand-in for restic.
pub fn world(behaviour: &str) -> World {
    let program = std::env::current_exe().unwrap();
    World::with_program(&program, &format!("{behaviour}\n{BEHAVIOUR}"))
}

fn place(world: &World) -> Place {
    let status = world.with(|backup| backup.status()).unwrap();
    status.places.into_iter().next().unwrap()
}

fn test(world: &World, place: Uuid) -> Option<Reason> {
    let tested = world.with(|backup| backup.test(place, None));
    tested.err().map(|failure| failure.reason)
}

fn change(world: &World, place: Uuid, change: impl FnOnce(&mut Store)) {
    let folder = world.drive(BLUE).join(format!("anima-backup/{place}"));
    let mut store = Store::read(&folder).unwrap();
    change(&mut store);
    store.write(&folder);
}

fn damage(world: &World, place: Uuid, text: &str) {
    change(world, place, |store| {
        store.damaged.insert(contents(text));
    });
}

fn open_jobs(world: &World) -> usize {
    let journal = Journal::open(&world.paths.jobs, Name::try_from("backup").unwrap()).unwrap();
    let jobs = journal.list().unwrap();
    jobs.iter().filter(|job| job.active()).count()
}

#[test]
fn months_of_failures_never_fill_the_job_list() {
    let world = world("");
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    world.run(&thing, place).unwrap();
    let good = world.copies().copies[0].copy.clone();
    world.nested.store(true, Ordering::Relaxed);
    let mut tries = 0;
    for _ in 0..34 {
        for wait in [16, 31, 61, 1332] {
            world.later(TimeDelta::minutes(wait));
            let runs = world.with(|backup| backup.run_due()).unwrap().runs;
            tries += runs.iter().filter(|run| run.reason.is_some()).count();
        }
    }
    assert!(tries > 128, "{tries} failures");
    assert_eq!(open_jobs(&world), 1);
    restore(&world, &good, &thing, None).unwrap();
    world.run("server", place).unwrap();
}

#[test]
fn a_cleanup_that_failed_waits_a_day() {
    let world = world(r#"case "$*" in *" prune"*) echo prune >> "$here/tried"; exit 1;; esac"#);
    let (id, _) = world.ready_place();
    for _ in 0..5 {
        world.run("server", id).unwrap();
    }
    world.later(TimeDelta::days(31));
    for _ in 0..50 {
        world.with(|backup| backup.run_due()).unwrap();
        world.later(TimeDelta::hours(1));
    }
    let tried = || {
        fs::read_to_string(world.root.join("bin/tried"))
            .unwrap()
            .lines()
            .count()
    };
    assert_eq!((tried(), open_jobs(&world)), (3, 1));
    assert!(place(&world).cleanup.next_at.unwrap() > world.now().timestamp());
    // A person need not wait.
    assert!(world.with(|backup| backup.clean(id, None)).is_err());
    assert_eq!(tried(), 4);
}

#[test]
fn a_test_reaches_each_of_many_things() {
    let world = world("");
    for number in 0..13 {
        world.folder(&format!("Folder {number}"), &[("a", &number.to_string())]);
    }
    let (id, _) = world.ready_place();
    world.with(|backup| backup.run_due()).unwrap();
    for _ in 0..2 {
        assert_eq!(test(&world, id), None);
        let tested = place(&world).test;
        assert_eq!(tested.state, TestState::FilesChecked);
        assert_eq!(tested.things.len(), 14);
        let whole = |thing: &anima_os_backup::answer::TestedThing| thing.result == HowTested::Whole;
        assert!(tested.things.iter().all(whole));
        assert_eq!(world.state(), Health::Ok);
        world.later(TimeDelta::days(31));
        world.with(|backup| backup.run_due()).unwrap();
    }
}

#[test]
fn files_that_failed_a_test_must_pass_before_another_sample_counts() {
    let world = world("");
    let texts: Vec<_> = (0..6).map(|number: u8| [b'a' + number; 8192]).collect();
    let films = world.folder("Films", &[]);
    for (number, text) in texts.iter().enumerate() {
        fs::write(films.path.join(number.to_string()), text).unwrap();
    }
    let (id, _) = world.ready_place();
    world.with(|backup| backup.run_due()).unwrap();
    damage(&world, id, str::from_utf8(&texts[2]).unwrap());
    // Room for two of the six files, so most samples miss the damage. The check reads one twelfth.
    world.free.store(10 * GIB + 22 * 1024, Ordering::Relaxed);
    let mut presses = 0;
    while test(&world, id).is_none() {
        presses += 1;
        assert!(presses < 200, "no test met the damage");
    }
    for _ in 0..12 {
        assert_eq!(test(&world, id), Some(Reason::Incomplete));
        assert_eq!(place(&world).cleanup.reason, Some(HeldBy::TestFailed));
    }
    // A person can let the cleanup go on. That makes the files no better.
    world.with(|backup| backup.agree(id, None)).unwrap();
    assert_eq!(place(&world).cleanup.reason, None);
    assert_eq!(world.state(), Health::NotTested);
    assert_eq!(test(&world, id), Some(Reason::Incomplete));

    change(&world, id, |store| store.damaged.clear());
    assert_eq!(test(&world, id), None);
    assert_eq!(place(&world).cleanup.reason, None);
    assert_eq!(world.state(), Health::Ok);
}

#[test]
fn contents_that_failed_a_check_are_read_again() {
    let world = world("");
    let photos = world.folder("Photos", &[("a", "earlier")]);
    let thing = format!("folder:{}", photos.id);
    let (id, _) = world.ready_place();
    world.run("server", id).unwrap();
    world.run(&thing, id).unwrap();
    fs::write(photos.path.join("a"), "present").unwrap();
    world.run(&thing, id).unwrap();
    // Only an earlier copy holds it, so only the check of one month can meet it.
    damage(&world, id, "earlier");
    let mut months = 0;
    while test(&world, id).is_none() {
        months += 1;
        assert!(months < 12, "no month met the damage");
        world.later(TimeDelta::days(30));
    }
    for _ in 0..3 {
        world.later(TimeDelta::days(30));
        assert_eq!(test(&world, id), Some(Reason::CheckFailed));
    }
    change(&world, id, |store| store.damaged.clear());
    assert_eq!(test(&world, id), None);
}

#[test]
fn a_failed_copy_that_is_gone_needs_a_check_of_all_contents() {
    let world = world("");
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (id, _) = world.ready_place();
    world.run(&thing, id).unwrap();
    world.run(&thing, id).unwrap();
    damage(&world, id, "a");
    assert_eq!(test(&world, id), Some(Reason::Incomplete));
    fs::write(photos.path.join("a"), "b").unwrap();
    world.run(&thing, id).unwrap();
    // The copy that failed goes. The first one holds the same contents.
    change(&world, id, |store| drop(store.copies.remove(1)));
    for _ in 0..2 {
        world.later(TimeDelta::days(30));
        assert_eq!(test(&world, id), Some(Reason::CheckFailed));
    }
    change(&world, id, |store| {
        store.copies.remove(0);
        store.damaged.clear();
    });
    assert_eq!(test(&world, id), None);
}

/// Copies the settings on each of these days, and gives the number of copies.
fn daily(world: &World, place: Uuid, days: u32) -> usize {
    for _ in 0..days {
        world.run("server", place).unwrap();
        world.later(TimeDelta::days(1));
    }
    world.copies().copies.len()
}

/// The work itself took some seconds.
fn in_a_month(world: &World, at: Option<i64>) {
    let month = (world.now() + TimeDelta::days(30)).timestamp();
    let near = at.is_some_and(|at| (month - 60..=month).contains(&at));
    assert!(near, "{at:?} is not a month from now, {month}");
}

fn set_clock(world: &World, change: i64, set: bool) {
    world.later(TimeDelta::days(change));
    world.clock_set.store(set, Ordering::Relaxed);
}

fn refuses_to_clean(world: &World, place: Uuid) {
    let clean = world.with(|backup| backup.clean(place, None));
    let agree = world.with(|backup| backup.agree(place, None));
    for refused in [clean, agree] {
        assert_eq!(refused.unwrap_err().reason, Reason::ClockNotSet);
    }
}

#[test]
fn a_clock_that_is_never_set_holds_the_cleanup_and_says_so() {
    let world = world("");
    let (id, _) = world.ready_place();
    set_clock(&world, 0, false);
    daily(&world, id, 90);
    world.with(|backup| backup.run_due()).unwrap();
    let cleanup = place(&world).cleanup;
    let held = (CleanupState::Held, Some(HeldBy::ClockNotSet), None);
    assert_eq!((cleanup.state, cleanup.reason, cleanup.next_at), held);
    refuses_to_clean(&world, id);

    set_clock(&world, 0, true);
    let cleanup = place(&world).cleanup;
    assert_eq!(
        (cleanup.state, cleanup.reason),
        (CleanupState::Scheduled, None)
    );
    assert!(cleanup.next_at.is_some());
}

#[test]
fn a_take_over_with_a_slow_clock_keeps_its_month_too() {
    let old = world("");
    let (made, key) = old.ready_place();
    let there = daily(&old, made, 90);
    let new = world("");
    new.later(old.now() - new.now());
    new.take_drive(&old);
    set_clock(&new, -400, false);
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: None,
        recovery_key: key,
    };
    let id = new.with(|backup| backup.adopt(&ask)).unwrap().place.id;
    new.with(|backup| backup.take_over(id)).unwrap();
    set_clock(&new, 400, true);
    new.with(|backup| backup.run_due()).unwrap();
    assert!(new.copies().copies.len() > there);
    in_a_month(&new, place(&new).cleanup.next_at);
}

#[test]
fn no_copy_is_deleted_before_the_clock_is_set() {
    let world = world("");
    let (id, _) = world.ready_place();
    let made = daily(&world, id, 18);
    set_clock(&world, 400, false);
    world.with(|backup| backup.run_due()).unwrap();
    refuses_to_clean(&world, id);
    assert!(world.copies().copies.len() >= made);
    set_clock(&world, -400, true);
    world.with(|backup| backup.run_due()).unwrap();
    assert!(world.copies().copies.len() >= made);
}

#[test]
fn copies_with_the_date_of_a_slow_clock_are_not_old() {
    let world = world("");
    let (id, _) = world.ready_place();
    set_clock(&world, -400, false);
    let made = daily(&world, id, 18);
    set_clock(&world, 400, true);
    for _ in 0..29 {
        world.with(|backup| backup.run_due()).unwrap();
        world.with(|backup| backup.clean(id, None)).unwrap();
        world.later(TimeDelta::days(1));
    }
    assert!(world.copies().copies.len() >= made + 29);
    world.later(TimeDelta::days(3));
    world.with(|backup| backup.run_due()).unwrap();
    assert!(world.copies().copies.len() < made + 29);
}

#[test]
fn a_place_that_a_wrong_clock_added_is_cleaned_after_a_month() {
    for wrong in [400, -400] {
        let world = world("");
        set_clock(&world, wrong, false);
        let (id, _) = world.ready_place();
        set_clock(&world, -wrong, true);
        world.with(|backup| backup.run_due()).unwrap();
        let cleanup = place(&world).cleanup;
        assert_eq!(cleanup.last_at, None);
        in_a_month(&world, cleanup.next_at);
        assert_eq!(place(&world).id, id);
    }
}
