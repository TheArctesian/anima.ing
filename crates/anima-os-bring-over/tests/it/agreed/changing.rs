//! What changes between two passes, and what the check counts as copied then.
use std::{
    cell::Cell,
    fs::{self, File},
    io::{Read as _, Write as _},
    os::unix::fs::symlink,
};

use anima_os_bring_over::{
    Error,
    engine::{again::Reading, names::Names},
};
use serde_json::json;
use uuid::Uuid;

use crate::world::{World, file_name, request};

thread_local! {
    static READS: Cell<u32> = const { Cell::new(0) };
}

#[test]
fn a_file_that_grows_between_the_passes_stays_at_the_source() {
    let world = World::new();
    world.write("source/share/v/log", "x");
    world.write("source/share/v/photo", "x");
    let job = world.approved(&["share/v"]);
    let log = world.path("source/share/v/log");
    let mut passes = 0;
    while world.state(job) != "done" {
        passes += 1;
        assert!(passes <= 5, "{}", world.job(job));
        let mut open = File::options().append(true).open(&log).unwrap();
        open.write_all(b"line\n").unwrap();
        world.run(job);
        let _ = world.change("approve", job);
    }
    let left = json!([{ "path": "share/v/log", "code": "changing" }]);
    assert_eq!(world.job(job)["check"]["left"], left);
    assert!(world.path("shared/v/photo").exists() && !world.path("shared/v/log").exists());
}

#[test]
fn one_change_does_not_leave_a_file_behind() {
    let world = World::new();
    world.write("source/share/v/letter", "x");
    let job = world.approved(&["share/v"]);
    for text in ["longer", "longer again"] {
        world.write("source/share/v/letter", text);
        world.run(job);
        assert_eq!(world.state(job), "ready");
        world.change("approve", job).unwrap();
    }
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.read("shared/v/letter"), "longer again");
}

/// The first film is copied, and then the job checks again because a part to leave out is gone.
fn checked_again(change: impl Fn(&World)) -> (World, Uuid) {
    let world = World::new();
    world.write("source/share/v/old/film", vec![1; 4 << 20]);
    world.write("source/share/v/private/p", "x");
    let mut asked = request(&["share/v"]);
    asked["items"][0]["skip"] = json!(["share/v/private"]);
    let job = world.start_with(&asked);
    world.run(job);
    world.change("approve", job).unwrap();
    let folder = world.path("source/share/v");
    symlink("/etc", folder.join("link")).unwrap();
    world.run(job);
    change(&world);
    fs::rename(folder.join("private"), folder.join("private 2")).unwrap();
    world.change("approve", job).unwrap();
    world.host.free.set(Some(100_000));
    world.run(job);
    assert_eq!(world.state(job), "ready", "{}", world.job(job));
    (world, job)
}

#[test]
fn only_a_copy_of_what_is_there_now_saves_room() {
    let (world, job) = checked_again(|_| {});
    assert_eq!(world.job(job)["check"]["fits"], true);

    for true_times in [true, false] {
        let (world, job) = checked_again(|world| {
            world.host.true_times.set(true_times);
            let folder = world.path("source/share/v");
            fs::rename(folder.join("old"), folder.join("new")).unwrap();
        });
        assert_eq!(world.job(job)["check"]["fits"], false, "{true_times}");
        assert_eq!(world.change("approve", job), Err(Error::NoSpace));
    }

    // Another film with the same size and the same time.
    let (world, job) = checked_again(|world| {
        let film = world.path("source/share/v/old/film");
        let time = fs::metadata(&film).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&film, vec![2; 4 << 20]).unwrap();
        let open = File::options().write(true).open(film).unwrap();
        open.set_modified(time).unwrap();
    });
    assert_eq!(world.job(job)["check"]["fits"], false);
}

const ENDLESS: Reading = Reading {
    file: |file, buffer| {
        if file_name(&*file) != "record" {
            return file.read(buffer);
        }
        READS.set(READS.get() + 1);
        assert!(READS.get() < 50, "it does not stop");
        buffer.fill(7);
        Ok(buffer.len())
    },
    folder: |open| Names::of(open),
};

#[test]
fn a_file_with_more_bytes_than_its_size_is_not_read_without_end() {
    let mut world = World::new();
    world.reading = ENDLESS;
    world.write("source/share/v/record", "x");
    let job = world.approved(&["share/v"]);
    world.run(job);
    let left = json!([{ "path": "share/v/record", "code": "changing" }]);
    assert_eq!(world.job(job)["check"]["left"], left);
    assert_eq!(READS.get(), 3, "one for each try");
}

#[test]
fn names_that_this_server_keeps_for_itself_stay_at_the_source() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    world.write("source/share/v/.anima-notes", "x");
    world.write("source/share/v/deep/.anima-old/f", "x");
    let job = world.approved(&["share/v"]);
    let left = world.job(job)["check"]["left"].clone();
    let mut left: Vec<_> = left.as_array().unwrap().iter().map(Clone::clone).collect();
    left.sort_by_key(ToString::to_string);
    let bad = |path: &str| json!({ "path": path, "code": "bad_path" });
    let expected = [bad("share/v/.anima-notes"), bad("share/v/deep/.anima-old")];
    assert_eq!(left, expected);
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert!(!world.path("shared/v/.anima-notes").exists());
    assert!(!world.path("shared/v/deep/.anima-old").exists());
}
