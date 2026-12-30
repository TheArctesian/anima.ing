//! Is it the file, or the way to it?
use std::{cell::Cell, fs, io::Read as _};

use anima_os_bring_over::{
    Error,
    engine::{again::Reading, names::Names},
};
use rustix::io::Errno;
use serde_json::json;

use crate::world::{World, drive_request, file_name};

thread_local! {
    /// The errors that the next reads of "photo" give.
    static ERRORS: Cell<Vec<Errno>> = const { Cell::new(Vec::new()) };
}

const FAILING: Reading = Reading {
    file: |file, buffer| {
        let name = file_name(&*file);
        if name.starts_with("BAD") {
            return Err(Errno::IO.into());
        }
        let mut errors = ERRORS.take();
        let next = (name == "photo").then(|| errors.pop()).flatten();
        ERRORS.set(errors);
        next.map_or_else(|| file.read(buffer), |errno| Err(errno.into()))
    },
    folder: |open| Names::of(open),
};

fn world(errors: &[Errno]) -> World {
    ERRORS.set(errors.to_vec());
    let mut world = World::new();
    world.reading = FAILING;
    world.write("source/share/v/photo", "x");
    world
}

#[test]
fn a_name_that_is_away_for_a_moment_comes_the_next_time() {
    let world = world(&[Errno::HOSTDOWN; 2]);
    let job = world.approved(&["share/v"]);
    let (photo, away) = (world.path("source/share/v/photo"), world.path("away"));
    let (from, to) = (photo.clone(), away.clone());
    world.on_attach(move |time| {
        if time == 2 {
            fs::rename(&from, &to).unwrap();
        }
        Ok(())
    });
    world.run(job);
    let left = json!([{ "path": "share/v/photo", "code": "unreadable" }]);
    assert_eq!(world.job(job)["check"]["left"], left);
    fs::rename(away, photo).unwrap();
    for _ in 0..2 {
        world.change("approve", job).unwrap();
        world.run(job);
    }
    assert_eq!(world.state(job), "done");
    assert_eq!(world.read("shared/v/photo"), "x");
}

#[test]
fn a_network_that_goes_away_three_times_does_not_blame_the_file() {
    let world = world(&[Errno::HOSTDOWN; 3]);
    let job = world.approved(&["share/v"]);
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
}

/// Btrfs can refuse to open a drive that is open already.
#[test]
fn bad_files_of_a_drive_do_not_open_it_a_second_time() {
    let world = world(&[]);
    for number in 0..20 {
        world.write(&format!("source/share/v/BAD{number}"), "x");
    }
    let job = world.start_with(&drive_request(&["share/v"]));
    world.run(job);
    world.change("approve", job).unwrap();
    let top = world.path("source");
    world.on_attach(move |_| {
        let mut open = fs::read_dir("/proc/self/fd").unwrap();
        let ours = |link: std::path::PathBuf| link.starts_with(&top);
        if open.any(|link| fs::read_link(link.unwrap().path()).is_ok_and(ours)) {
            return Err(Error::SourceGone);
        }
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    assert_eq!(world.job(job)["check"]["leftCount"], 20);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_drive_that_gives_no_byte_any_more_is_gone_and_no_file_is_blamed() {
    let world = world(&[]);
    world.write("source/share/v/BAD", "x");
    let job = world.start_with(&drive_request(&["share/v"]));
    world.run(job);
    world.change("approve", job).unwrap();
    world.host.answers.set(false);
    world.on_attach(|time| {
        if time == 1 {
            Ok(())
        } else {
            Err(Error::SourceGone)
        }
    });
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("interrupted".into(), "source_gone".into()));
    assert_eq!(world.job(job)["check"]["left"], json!([]));
}
