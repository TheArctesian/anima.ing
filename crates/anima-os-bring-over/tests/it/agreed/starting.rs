//! The moments before a unit works on a job and after it told its result.
mod table;

use std::{
    collections::BTreeSet,
    fs::{self, File},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime},
};

use anima_os_bring_over::{Error, work::run::run};
use anima_os_jobs::{Journal, Name};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::World;

fn world() -> World {
    let world = World::new();
    world.write("source/share/v/a", "x");
    world
}

/// The state that the journal holds, which other programs of the server read too.
fn saved(world: &World, job: Uuid) -> Value {
    let row = world.read(&format!("persist-jobs/bring-over/{job}.json"));
    serde_json::from_str::<Value>(&row).unwrap()["state"].clone()
}

/// A copy that lost its source. The source is there again.
fn interrupted(world: &World) -> Uuid {
    let job = world.approved(&["share/v"]);
    lose(world, job);
    job
}

fn lose(world: &World, job: Uuid) {
    world.on_attach(|_| Err(Error::SourceGone));
    world.run(job);
    assert_eq!(world.state(job), "interrupted");
    world.on_attach(|_| Ok(()));
}

#[test]
fn a_unit_that_starts_does_not_interrupt_a_job_that_waits_for_its_own() {
    let world = world();
    let (first, second) = (world.start(&["share/v"]), world.start(&["share/v"]));
    world.run(first);
    assert_eq!(saved(&world, second), "queued");
    assert_eq!(world.state(second), "checking");
}

#[test]
fn a_job_whose_unit_starts_is_not_interrupted() {
    let world = world();
    let job = interrupted(&world);
    world.change("resume", job).unwrap();
    assert_eq!(world.state(job), "copying");
    assert_eq!(world.change("resume", job), Err(Error::NotReady));
    // The unit ran, so its own result counts at once.
    lose(&world, job);
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_unit_that_never_comes_leaves_the_job_interrupted() {
    let world = world();
    let job = interrupted(&world);
    world.host.launch_fails.set(true);
    world.change("resume", job).unwrap_err();
    assert_eq!(world.state(job), "interrupted");
    world.host.launch_fails.set(false);
    world.change("resume", job).unwrap();
    age(&world, job);
    assert_eq!(world.state(job), "interrupted");
    world.change("resume", job).unwrap();
    assert_eq!(world.state(job), "copying");
}

#[test]
fn a_power_loss_while_the_unit_starts_interrupts_the_job() {
    let world = world();
    let job = interrupted(&world);
    world.change("resume", job).unwrap();
    for entry in fs::read_dir(world.path("run")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    assert_eq!(world.state(job), "interrupted");
    world.ask("recover", &json!({})).unwrap();
    assert_eq!(world.state(job), "copying");
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_copy_whose_unit_starts_is_the_one_copy_and_can_pause() {
    let world = world();
    let job = interrupted(&world);
    let other = world.ready(&["share/v"]);
    world.change("resume", job).unwrap();
    assert_eq!(world.change("approve", other).unwrap_err().code(), "busy");
    world.change("pause", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "paused");
}

#[test]
fn a_job_is_ready_only_when_it_takes_the_approval() {
    let world = world();
    let job = world.ready(&["share/v"]);
    let name = |text: &str| Name::try_from(text.to_owned()).unwrap();
    let journal = Journal::open(&world.setting().jobs, name("bring-over")).unwrap();
    // The unit saved the check and did not tell the journal yet.
    let worker = journal.start(job, 1).unwrap();
    assert_eq!(world.change("approve", job), Err(Error::NotReady));
    assert_eq!(world.state(job), "checking");
    worker.wait(name("ready"), 1).unwrap();
    assert_eq!(world.state(job), "ready");
    world.change("approve", job).unwrap();
}

fn age(world: &World, job: Uuid) {
    let mark = File::open(world.path(&format!("run/{job}.launched"))).unwrap();
    let before = SystemTime::now() - Duration::from_secs(61);
    mark.set_modified(before).unwrap();
}

#[test]
fn a_unit_that_cannot_reach_the_journal_fails_and_comes_again() {
    let world = world();
    let job = world.approved(&["share/v"]);
    age(&world, job);
    let journal = File::open(world.path("persist-jobs/bring-over/lock")).unwrap();
    journal.lock().unwrap();
    let ended = run(&world.setting(), job).map_err(Error::code);
    drop(journal);
    // The system starts the unit again after 30 seconds, and only when it failed.
    assert_eq!(ended, Err("busy"));
    assert_eq!(world.state(job), "copying");
    age(&world, job);
    assert_eq!(world.state(job), "interrupted");
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_cancel_that_is_refused_starts_no_unit() {
    let world = world();
    let job = interrupted(&world);
    let journal = File::open(world.path("persist-jobs/bring-over/lock")).unwrap();
    journal.lock().unwrap();
    let refused = world.change("cancel", job).map_err(Error::code);
    drop(journal);
    assert_eq!(refused, Err("busy"));
    assert_eq!(world.state(job), "interrupted");
}

#[test]
fn a_look_at_the_jobs_does_not_send_a_unit_away() {
    let world = world();
    let job = world.approved(&["share/v"]);
    let look = File::open(world.path(&format!("run/{job}.run"))).unwrap();
    look.lock_shared().unwrap();
    let looks = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        drop(look);
    });
    world.run(job);
    looks.join().unwrap();
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_job_that_goes_on_never_looks_interrupted() {
    let world = world();
    let (root, ends) = (world.path(""), Arc::new(AtomicBool::new(false)));
    let end = Arc::clone(&ends);
    let looks = std::thread::spawn(move || {
        let (world, mut seen) = (World::again(&root), BTreeSet::new());
        while !end.load(Ordering::Relaxed) {
            let status = world.ask("status", &json!({})).unwrap();
            let jobs = status["jobs"].as_array().unwrap();
            seen.extend(jobs.iter().map(|job| job["state"].to_string()));
        }
        seen
    });
    for _ in 0..15 {
        let job = world.approved(&["share/v"]);
        world.change("pause", job).unwrap();
        world.run(job);
        world.change("resume", job).unwrap();
        world.change("pause", job).unwrap();
        world.run(job);
        world.change("cancel", job).unwrap();
        world.run(job);
        assert_eq!(world.state(job), "cancelled");
    }
    ends.store(true, Ordering::Relaxed);
    let seen = looks.join().unwrap();
    assert!(!seen.contains("\"interrupted\""), "{seen:?}");
}
