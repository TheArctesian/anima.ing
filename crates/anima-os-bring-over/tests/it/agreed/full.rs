//! The drive that holds the shared folder and the records is full.
//!
//! It needs a small drive of its own: run it with `TMPDIR` at a file system of 64 MiB.
use std::{fs, os::unix::fs::symlink};

use anima_os_bring_over::work::run::run;
use uuid::Uuid;

use crate::world::World;

/// A full drive with a stopped copy, and the folder of the source, which is on another drive.
fn full(files: u8) -> (World, Uuid, tempfile::TempDir) {
    let world = World::new();
    let source = tempfile::tempdir_in("/var/tmp").unwrap();
    let folder = source.path().join("a");
    fs::create_dir(&folder).unwrap();
    for number in 0..files {
        fs::write(folder.join(number.to_string()), vec![number; 8 << 20]).unwrap();
    }
    for number in 0..60 {
        let name = format!("a link with a rather long name to fill the record of the job {number}");
        symlink("/etc", folder.join(name)).unwrap();
    }
    symlink(source.path(), world.path("source/one")).unwrap();
    let job = world.approved(&["one/a"]);
    (world, job, source)
}

#[track_caller]
fn nothing_stays(world: &World, job: Uuid) {
    assert_eq!(world.shared(), crate::world::NO_NAMES);
    assert!(!world.path(&format!("state/{job}.secret")).exists());
}

#[test]
#[ignore = "needs TMPDIR at a file system of 64 MiB"]
fn a_copy_that_fills_the_drive_of_the_records_ends_and_makes_room() {
    let (world, job, _source) = full(9);
    run(&world.setting(), job).unwrap();
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("failed".into(), "no_space".into()));
    nothing_stays(&world, job);
}

/// Other programs take the rest of the drive while the copy rests.
fn fill(world: &World) {
    use std::io::Write as _;
    let mut file = fs::File::create(world.path("other")).unwrap();
    for size in [1 << 20, 4096, 1] {
        while file.write_all(&vec![0; size]).is_ok() {}
    }
}

#[test]
#[ignore = "needs TMPDIR at a file system of 64 MiB"]
fn cancel_works_on_a_full_drive() {
    let (world, job, _source) = full(3);
    symlink("/etc", world.path("source/one/a/new")).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "ready");
    fill(&world);
    world.change("cancel", job).unwrap();
    run(&world.setting(), job).unwrap();
    assert_eq!(world.state(job), "cancelled");
    nothing_stays(&world, job);
}

#[test]
#[ignore = "needs TMPDIR at a file system of 64 MiB"]
fn a_run_that_starts_on_a_full_drive_ends_the_job() {
    let (world, job, _source) = full(3);
    symlink("/etc", world.path("source/one/a/new")).unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    fill(&world);
    run(&world.setting(), job).unwrap();
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("failed".into(), "no_space".into()));
    nothing_stays(&world, job);
}
