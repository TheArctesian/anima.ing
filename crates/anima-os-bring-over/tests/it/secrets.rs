//! The password is in one private file while the job is open, and nowhere after it.
use std::{fs, os::unix::fs::PermissionsExt as _};

use anima_os_bring_over::Error;
use serde_json::json;

use crate::world::{NO_FILES, PASSWORD, World, request};

fn world() -> World {
    let world = World::new();
    world.write("source/one/a/file", "first");
    world.write("source/two/b/file", "second");
    world
}

#[test]
fn the_password_is_only_in_its_private_file() {
    let world = world();
    let job = world.approved(&["one/a"]);
    let found = world.holds(PASSWORD);
    assert_eq!(found, [world.path(&format!("state/{job}.secret"))]);
    let mode = std::fs::metadata(&found[0]).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(!world.job(job).to_string().contains(PASSWORD));
}

#[test]
fn each_end_deletes_the_password() {
    let world = world();
    let both = ["one/a", "two/b"];
    let gone = |end: &str, job| {
        assert_eq!(world.state(job), end);
        assert!(
            world.holds(PASSWORD).is_empty(),
            "{end}: {:?}",
            world.holds(PASSWORD)
        );
    };
    let job = world.start(&both);
    world.change("cancel", job).unwrap();
    gone("cancelled", job);

    let job = world.ready(&both);
    world.change("cancel", job).unwrap();
    world.run(job);
    gone("cancelled", job);

    let job = world.start(&both);
    world.on_attach(|_| Err(Error::SignInRefused));
    world.run(job);
    gone("failed", job);

    world.on_attach(|_| Ok(()));
    let job = world.approved(&both);
    world.on_attach(|time| {
        if time == 2 {
            Err(Error::NoSpace)
        } else {
            Ok(())
        }
    });
    world.run(job);
    gone("failed", job);

    world.on_attach(|_| Ok(()));
    let job = world.approved(&both);
    world.run(job);
    gone("done", job);
}

#[test]
fn a_lost_password_is_not_an_anonymous_sign_in() {
    let world = world();
    let job = world.approved(&["one/a"]);
    std::fs::remove_file(world.path(&format!("state/{job}.secret"))).unwrap();
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("interrupted", "failed")
    );
}

#[test]
fn a_refused_request_saves_no_password() {
    let world = world();
    world.host.addresses.replace(vec!["8.8.8.8:445"]);
    let refused = world.ask("start", &request(&["one/a"]));
    assert_eq!(refused, Err(Error::NotPrivate));
    let mut request = request(&["one/a"]);
    request["folder"] = json!(uuid::Uuid::now_v7());
    world.host.addresses.replace(vec!["192.168.1.9:445"]);
    assert_eq!(
        world.ask("start", &request).unwrap_err().code(),
        "not_found"
    );
    assert_eq!(world.holds(PASSWORD), NO_FILES);
}

#[test]
fn a_start_that_fails_keeps_no_password() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    let first = world.ready(&["one/a"]);
    let lock = fs::File::options()
        .write(true)
        .open(world.path("persist-jobs/bring-over/lock"));
    let lock = lock.unwrap();
    lock.lock().unwrap();
    let answer = world.ask("start", &request(&["one/a"]));
    assert_eq!(answer.map_err(Error::code), Err("busy"));
    drop(lock);
    world.change("cancel", first).unwrap();
    world.run(first);
    assert_eq!(world.holds(PASSWORD), NO_FILES);
    let records = fs::read_dir(world.path("state")).unwrap();
    assert_eq!(records.count(), 1, "the record of the first job");
}
