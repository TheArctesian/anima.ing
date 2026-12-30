//! A file with new bytes, and with the size and the time that it had before.
use std::{
    cell::Cell,
    fs::{self, File},
    io::Read as _,
    os::unix::fs::{MetadataExt as _, symlink},
    path::Path,
    time::Duration,
};

use anima_os_bring_over::{
    Error,
    engine::{again::Reading, names::Names},
};
use rustix::io::Errno;
use serde_json::Value;
use uuid::Uuid;

use crate::world::{World, drive_request, file_name, request};

const OLD: &str = "OLD CONTENT";
const NEW: &str = "NEW CONTENT";

thread_local! {
    /// The source gives other bytes for "vault", and nothing else shows it.
    static SECRET: Cell<bool> = const { Cell::new(false) };
    /// How often a file "vault" was read from its start to its end.
    static READ: Cell<u32> = const { Cell::new(0) };
    /// So many reads of a file "stops" still fail.
    static FAILS: Cell<u32> = const { Cell::new(0) };
}

const WATCHED: Reading = Reading {
    file: |file, buffer| {
        let count = file.read(buffer)?;
        match &*file_name(&*file) {
            "vault" if count == 0 => READ.set(READ.get() + 1),
            "vault" if SECRET.get() => buffer[..count].copy_from_slice(&NEW.as_bytes()[..count]),
            "stops" if FAILS.get() > 0 => {
                FAILS.set(FAILS.get() - 1);
                return Err(Errno::IO.into());
            }
            _ => {}
        }
        Ok(count)
    },
    folder: |open| Names::of(open),
};

fn world(true_times: bool) -> World {
    SECRET.set(false);
    READ.set(0);
    let mut world = World::new();
    world.reading = WATCHED;
    world.host.true_times.set(true_times);
    world.write("source/share/v/vault", OLD);
    world.write("source/share/w/stops", "x");
    world
}

/// What some programs do with a container or a mail box.
fn write_in_secret(file: &Path, text: &str) {
    let time = fs::metadata(file).unwrap().modified().unwrap();
    // The clock of the time of a change has steps.
    std::thread::sleep(Duration::from_millis(20));
    fs::write(file, text).unwrap();
    let open = File::options().write(true).open(file).unwrap();
    open.set_modified(time).unwrap();
}

fn approved(world: &World, request: &Value) -> Uuid {
    let job = world.start_with(request);
    world.run(job);
    world.change("approve", job).unwrap();
    job
}

/// A job that copied all, and that asked again because of a new link.
fn approved_again(world: &World, request: &Value) -> Uuid {
    let job = approved(world, request);
    symlink("/etc", world.path("source/share/v/link")).unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    job
}

#[test]
fn new_bytes_between_two_approvals_are_copied() {
    for true_times in [true, false] {
        let world = world(true_times);
        let job = approved_again(&world, &request(&["share/v"]));
        write_in_secret(&world.path("source/share/v/vault"), NEW);
        world.run(job);
        assert_eq!(world.state(job), "done");
        assert_eq!(world.read("shared/v/vault"), NEW, "{true_times}");
    }
}

#[test]
fn new_bytes_after_a_lost_network_are_copied() {
    for true_times in [true, false] {
        let world = world(true_times);
        world.write("source/two/b", "x");
        let job = approved(&world, &request(&["share/v", "two"]));
        let vault = world.path("source/share/v/vault");
        world.on_attach(move |time| {
            if time == 2 {
                write_in_secret(&vault, NEW);
                return Err(Error::NoAnswer);
            }
            Ok(())
        });
        world.run(job);
        assert_eq!(world.state(job), "done");
        assert_eq!(world.read("shared/v/vault"), NEW, "{true_times}");
    }
}

#[test]
fn where_no_time_proves_it_a_file_of_an_earlier_run_is_read_again() {
    for (true_times, expected) in [(true, OLD), (false, NEW)] {
        let world = world(true_times);
        let job = approved_again(&world, &request(&["share/v"]));
        SECRET.set(true);
        world.run(job);
        assert_eq!(world.state(job), "done");
        assert_eq!(world.read("shared/v/vault"), expected);
    }
}

#[test]
fn a_file_that_is_read_again_and_is_the_same_is_not_written_again() {
    let world = world(false);
    let job = approved_again(&world, &request(&["share/v"]));
    let staged = world.path(&format!("shared/.anima-bring-{job}/0/vault"));
    let before = fs::metadata(staged).unwrap().ino();
    assert_eq!(READ.get(), 1);
    // It needs no room either.
    world.run(job);
    assert_eq!((world.state(job), READ.get()), ("done".into(), 2));
    let after = fs::metadata(world.path("shared/v/vault")).unwrap().ino();
    assert_eq!(before, after);
}

/// The bytes of the first copy come back after another copy took their place.
#[test]
fn old_bytes_that_come_back_are_copied_again() {
    for (pick, true_times) in [
        (request(&["share/v"]), false),
        (drive_request(&["share/v"]), false),
        (drive_request(&["share/v"]), true),
    ] {
        let world = world(true_times);
        let job = approved_again(&world, &pick);
        let vault = world.path("source/share/v/vault");
        write_in_secret(&vault, NEW);
        symlink("/etc", world.path("source/share/v/another")).unwrap();
        world.run(job);
        let staged = format!("shared/.anima-bring-{job}/0/vault");
        assert_eq!(
            (world.state(job), world.read(&staged)),
            ("ready".into(), NEW.into())
        );
        write_in_secret(&vault, OLD);
        world.change("approve", job).unwrap();
        world.run(job);
        assert_eq!(world.state(job), "done");
        assert_eq!(world.read("shared/v/vault"), OLD, "{true_times}");
    }
}

/// A person can change a drive at another computer while the job waits for it. A server that comes
/// back must not cost all that was read.
#[test]
fn inside_one_run_only_a_drive_is_read_again() {
    let picks = ["share/v", "share/w"];
    for (request, true_times, reads) in [
        (request(&picks), false, 1),
        (drive_request(&picks), true, 1),
        (drive_request(&picks), false, 2),
    ] {
        let world = world(true_times);
        world.host.answers.set(false);
        let job = approved(&world, &request);
        world.on_attach(|time| {
            if time == 2 {
                return Err(Error::SourceGone);
            }
            Ok(())
        });
        FAILS.set(2);
        world.run(job);
        assert_eq!((world.state(job), READ.get()), ("done".into(), reads));
    }
}
