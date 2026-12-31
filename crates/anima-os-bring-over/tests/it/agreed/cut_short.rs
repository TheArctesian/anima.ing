//! A job whose unit stopped between two steps, and a cancel that could not end at once.
use std::{fs, path::PathBuf};

use anima_os_bring_over::{Error, work::run::run};
use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_FILES, NO_NAMES, PASSWORD, World};

/// The record says "ready" and the journal does not know it.
fn half_ready(world: &World, job: Uuid) {
    // A folder in the place of the wish to pause cannot be removed as a file.
    let wish = world.path(&format!("state/{job}.pause"));
    fs::create_dir(&wish).unwrap();
    run(&world.setting(), job).unwrap_err();
    fs::remove_dir(wish).unwrap();
    assert_eq!(world.state(job), "interrupted");
}

fn restart(world: &World) {
    for entry in fs::read_dir(world.path("run")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    world.host.launched.borrow_mut().clear();
    world.ask("recover", &json!({})).unwrap();
}

#[test]
fn a_stop_before_the_journal_knows_that_a_job_is_ready() {
    for words in ["resume", "recover"] {
        let world = World::new();
        world.write("source/share/v/a", "x");
        let job = world.start(&["share/v"]);
        half_ready(&world, job);
        if words == "resume" {
            world.change("resume", job).unwrap();
        } else {
            restart(&world);
            assert_eq!(*world.host.launched.borrow(), [job]);
        }
        world.run(job);
        assert_eq!(world.state(job), "ready");
        world.change("approve", job).unwrap();
        world.run(job);
        assert_eq!(world.state(job), "done");
    }
}

/// An older version of this program left it so.
#[test]
fn a_ready_job_that_wants_to_run_comes_free_at_the_next_start() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.ready(&["share/v"]);
    let path = format!("state/{job}.json");
    let text = world.read(&path);
    let stuck = text.replace(r#""wanted":false"#, r#""wanted":true"#);
    assert_ne!(text, stuck);
    world.write(&path, stuck);
    restart(&world);
    world.change("approve", job).unwrap();
}

/// The row of the job in the journal.
fn row(world: &World, job: Uuid) -> PathBuf {
    let rows = world.path("persist-jobs");
    let mut found = world.holds(&job.to_string()).into_iter();
    found.find(|path| path.starts_with(&rows)).unwrap()
}

#[test]
fn a_resume_does_not_hide_that_nothing_is_left() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.approved(&["share/v"]);
    world.on_attach(|_| Err(Error::SourceGone));
    world.run(job);
    let interrupted = fs::read(row(&world, job)).unwrap();
    world.on_attach(|_| Ok(()));
    fs::remove_dir_all(world.path("source/share/v")).unwrap();
    world.change("resume", job).unwrap();
    world.run(job);
    // The journal did not hear that the job is ready.
    fs::write(row(&world, job), interrupted).unwrap();
    assert_eq!(world.state(job), "interrupted");
    world.change("resume", job).unwrap();
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("ready".into(), "not_found".into()));
}

/// A job that has its files, was cancelled, and could not ask for its folder.
fn cancelled_without_folders() -> (World, Uuid) {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.approved(&["share/v"]);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::Busy("maintenance")));
    world.run(job);
    assert_eq!(world.state(job), "interrupted");
    world.change("cancel", job).unwrap();
    world.host.shelf_fails.set(true);
    world.run(job);
    let found = world.job(job);
    assert_eq!(
        (&found["state"], &found["cancelling"]),
        (&json!("interrupted"), &json!(true))
    );
    assert_eq!(found["error"]["code"], "folders_unavailable");
    world.host.shelf_fails.set(false);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Ok(()));
    (world, job)
}

#[track_caller]
fn is_cancelled(world: &World, job: Uuid) {
    world.run(job);
    assert_eq!(world.state(job), "cancelled", "{}", world.job(job));
    assert_eq!(world.shared(), NO_NAMES);
    assert_eq!(world.holds(PASSWORD), NO_FILES);
    assert!(!world.path(&format!("state/{job}.cancel")).exists());
}

#[test]
fn a_cancel_that_could_not_end_can_be_asked_again() {
    let (world, job) = cancelled_without_folders();
    world.host.launched.borrow_mut().clear();
    world.change("cancel", job).unwrap();
    assert_eq!(*world.host.launched.borrow(), [job]);
    is_cancelled(&world, job);
}

#[test]
fn a_cancel_while_the_names_are_given_survives_a_restart() {
    let (world, job) = cancelled_without_folders();
    restart(&world);
    assert_eq!(world.job(job)["cancelling"], true);
    assert_eq!(*world.host.launched.borrow(), [job]);
    is_cancelled(&world, job);
}

/// The folders answer again after some tries.
#[test]
fn a_cancel_while_the_names_are_given_waits_for_the_folders() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.approved(&["share/v"]);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::Busy("maintenance")));
    world.run(job);
    world.change("cancel", job).unwrap();
    world.host.shelf_away_for.set(3);
    is_cancelled(&world, job);
}

/// The record says that the job ends, and the journal never heard of the wish.
#[test]
fn a_restart_in_the_middle_of_a_cancel_ends_it() {
    let (world, job) = cancelled_without_folders();
    let before = fs::read(row(&world, job)).unwrap();
    is_cancelled(&world, job);
    fs::write(row(&world, job), before).unwrap();
    let path = format!("state/{job}.json");
    assert!(world.read(&path).contains("cancelled"));
    restart(&world);
    is_cancelled(&world, job);
}

#[test]
fn a_folder_at_its_limit_while_the_names_are_given_shows_its_room() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    world.host.free.set(Some(10 << 20));
    let job = world.approved(&["share/v"]);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::FolderFull));
    world.host.free.set(Some(0));
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["error"]["code"], "no_space");
    assert_eq!(
        (&found["check"]["fits"], &found["check"]["freeBytes"]),
        (&json!(false), &json!(0))
    );
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Ok(()));
    assert_eq!(world.change("resume", job), Err(Error::NoSpace));
    world.host.free.set(Some(1 << 20));
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

/// The journal says already that the names come next, and the record does not.
#[test]
fn a_cancel_between_the_copy_and_the_names_is_accepted() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.approved(&["share/v"]);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::Busy("maintenance")));
    world.run(job);
    let path = format!("state/{job}.json");
    let text = world.read(&path);
    let before = text.replace(r#""step":"placing""#, r#""step":"copying""#);
    assert_ne!(text, before);
    world.write(&path, before);
    world.change("cancel", job).unwrap();
    is_cancelled(&world, job);
}
