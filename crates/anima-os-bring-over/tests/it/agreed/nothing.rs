//! A job whose source has nothing to bring.
use std::fs;

use anima_os_bring_over::Error;

use crate::world::{NO_NAMES, World, drive_request};

#[test]
fn an_empty_drive_is_not_done() {
    let world = World::new();
    let job = world.start_with(&drive_request(&[""]));
    world.run(job);
    world.change("approve", job).unwrap();
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("ready".into(), "not_found".into()));
    let refused = world.change("approve", job).map_err(Error::code);
    assert_eq!(refused.err(), Some("not_found"));
}

#[test]
fn a_job_with_nothing_left_to_bring_says_so_and_can_only_be_cancelled() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    fs::remove_dir_all(world.path("source/share/photos")).unwrap();
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("ready".into(), "not_found".into()));
    let refused = |words: &str| world.change(words, job).map_err(Error::code).err();
    assert_eq!(refused("approve"), Some("not_found"));
    assert_eq!(refused("resume"), Some("not_ready"));
    world.change("cancel", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "cancelled");
    assert_eq!(world.shared(), NO_NAMES);
}
