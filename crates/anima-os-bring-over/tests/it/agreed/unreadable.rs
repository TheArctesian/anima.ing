//! A file or a folder that a failing drive or a server does not give.
use std::{
    cell::Cell,
    fs::File,
    io::{self, Read as _, Seek as _},
};

use anima_os_bring_over::{Error, engine::again::Reading, engine::names::Names};
use rustix::io::Errno;
use serde_json::{Value, json};

use crate::world::{World, file_name};

thread_local! {
    static BAD_READS: Cell<usize> = const { Cell::new(0) };
}

fn failed(errno: Errno) -> io::Error {
    BAD_READS.set(BAD_READS.get() + 1);
    errno.into()
}

/// Each file "BAD" has a bad block after 2 MiB, and each file "ODD" cannot be read in this way.
const FAILING: Reading = Reading {
    file: |file: &mut File, buffer| match &*file_name(&*file) {
        "BAD" if file.stream_position()? >= 2 << 20 => Err(failed(Errno::IO)),
        "ODD" => Err(failed(Errno::OPNOTSUPP)),
        _ => file.read(buffer),
    },
    folder: |open| {
        if file_name(open) == "BAD FOLDER" {
            BAD_READS.set(BAD_READS.get() + 1);
            return Err(Errno::IO);
        }
        Names::of(open)
    },
};

fn world() -> World {
    BAD_READS.set(0);
    let mut world = World::new();
    world.reading = FAILING;
    world
}

fn left(world: &World, job: uuid::Uuid) -> Value {
    world.job(job)["check"]["left"].clone()
}

#[test]
fn one_bad_file_does_not_hold_the_others_up() {
    let world = world();
    for name in ["a", "BAD", "c", "d"] {
        world.write(&format!("source/one/a/{name}"), vec![1; 3 << 20]);
    }
    world.write("source/one/a/ODD", "x");
    world.write("source/one/z/f", "x");
    let job = world.approved(&["one/a", "one/z"]);
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    let found = world.job(job);
    let count = (&found["check"]["files"], &found["check"]["leftCount"]);
    assert_eq!(count, (&json!(4), &json!(2)));
    assert_eq!(found["changed"]["files"], 6);
    let codes = left(&world, job);
    let codes = codes.as_array().unwrap().iter();
    assert!(codes.clone().all(|left| left["code"] == "unreadable"));
    let reads = BAD_READS.get();
    assert!(reads <= 6, "{reads}");

    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(
        BAD_READS.get(),
        reads,
        "a drive that fails is not read again"
    );
    assert!(!world.path("shared/a/BAD").exists());
    assert!(world.path("shared/z/f").exists() && world.path("shared/a/d").exists());
}

#[test]
fn a_folder_that_cannot_be_read_is_named_at_the_check() {
    let world = world();
    world.write("source/one/a/BAD FOLDER/f", "x");
    world.write("source/one/a/g", "x");
    let job = world.ready(&["one/a"]);
    let expected = json!([{ "path": "one/a/BAD FOLDER", "code": "unreadable" }]);
    assert_eq!(left(&world, job), expected);
    let reads = BAD_READS.get();
    assert!(reads <= 4, "{reads}");
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
    assert_eq!(BAD_READS.get(), reads);
}

#[test]
fn a_source_that_does_not_answer_is_gone_and_no_file_is_blamed() {
    let world = world();
    world.write("source/one/a/BAD", vec![1; 3 << 20]);
    let job = world.approved(&["one/a"]);
    world.on_attach(|time| {
        if time == 1 {
            Ok(())
        } else {
            Err(Error::NoAnswer)
        }
    });
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("interrupted".into(), "no_answer".into()));
    assert_eq!(left(&world, job), json!([]));
}

#[test]
fn a_file_that_makes_the_drive_go_away_is_left_behind_in_the_end() {
    let world = world();
    world.write("source/one/a/BAD", vec![1; 3 << 20]);
    world.write("source/one/a/z", "x");
    let job = world.approved(&["one/a"]);
    // The drive comes back each time, but not at once.
    world.on_attach(|time| {
        if time % 2 == 1 {
            Ok(())
        } else {
            Err(Error::SourceGone)
        }
    });
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    assert_eq!(
        left(&world, job),
        json!([{ "path": "one/a/BAD", "code": "unreadable" }])
    );
    let reads = BAD_READS.get();
    assert!(reads <= 10, "{reads}");
}

#[test]
fn a_new_check_remembers_the_bad_file() {
    let world = world();
    world.write("source/one/a/BAD", vec![1; 3 << 20]);
    world.write("source/one/a/g", "x");
    world.write("source/one/z/f", "x");
    let job = world.approved(&["one/a", "one/z"]);
    world.run(job);
    world.change("approve", job).unwrap();
    let taken = world.path("shared/z");
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let _ = std::fs::create_dir(&taken);
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    let expected = json!([
        { "path": "one/z", "code": "name_taken" },
        { "path": "one/a/BAD", "code": "unreadable" }
    ]);
    assert_eq!(left(&world, job), expected);
}

#[test]
fn a_pause_does_not_forget_the_bad_files() {
    let world = world();
    world.write("source/one/a/ODD", "x");
    world.write("source/two/b", "x");
    let job = world.approved(&["one/a", "two"]);
    let root = world.host.root.clone();
    // The first connection, the one after the bad file, and then the second share.
    world.on_attach(move |time| {
        if time == 3 {
            World::again(&root).change("pause", job).unwrap();
            return Err(Error::NoAnswer);
        }
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "paused");
    let reads = BAD_READS.get();
    assert!(reads > 0);
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    assert_eq!(BAD_READS.get(), reads);
}
