//! The moments before a unit works on a job and after it told its result.
use std::{
    fs::{self, File},
    time::{Duration, SystemTime},
};

use anima_os_bring_over::Error;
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
    let mark = File::open(world.path(&format!("run/{job}.launched"))).unwrap();
    let before = SystemTime::now() - Duration::from_secs(61);
    mark.set_modified(before).unwrap();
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
