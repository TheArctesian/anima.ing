//! A job from the request to its end.
use std::collections::BTreeSet;

use anima_os_bring_over::Error;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::{FOLDER, NO_NAMES, World, request};

fn with_two_shares() -> World {
    let world = World::new();
    world.write("source/share/photos/2019/rome", "12345");
    world.write("source/films/old/film", "123");
    world
}

#[test]
fn check_approve_copy_done() {
    let world = with_two_shares();
    let job = world.start(&["share/photos", "films"]);
    assert_eq!(world.state(job), "checking");
    world.run(job);
    let seen = world.job(job);
    assert_eq!(seen["state"], "ready");
    assert_eq!(
        seen["check"],
        json!({ "files": 2, "bytes": 8, "freeBytes": 1 << 30, "fits": true, "left": [], "leftCount": 0, "warnings": [] })
    );
    assert_eq!(
        world.shared(),
        NO_NAMES,
        "nothing is written before a person agrees"
    );

    world.change("approve", job).unwrap();
    assert_eq!(world.state(job), "copying");
    world.run(job);
    let seen = world.job(job);
    assert_eq!(
        (&seen["state"], &seen["error"]),
        (&json!("done"), &Value::Null)
    );
    assert_eq!(seen["done"], json!({ "files": 2, "bytes": 8 }));
    assert_eq!(world.shared(), ["films", "photos"]);
    assert_eq!(world.read("shared/photos/2019/rome"), "12345");
    assert_eq!(world.read("shared/films/old/film"), "123");
    assert_eq!(world.read("source/share/photos/2019/rome"), "12345");

    // The unit may start again at each time.
    world.run(job);
    assert_eq!(world.state(job), "done");
    world.change("dismiss", job).unwrap();
    assert_eq!(world.job(job), Value::Null);
}

#[test]
fn a_job_has_each_field_that_the_console_reads() {
    let world = with_two_shares();
    let job = world.job(world.start(&["films"]));
    let names: BTreeSet<_> = job
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let expected = [
        "id",
        "state",
        "from",
        "folder",
        "items",
        "skipped",
        "placed",
        "check",
        "changed",
        "done",
        "error",
        "cancelling",
        "cut",
        "createdAt",
        "endedAt",
    ];
    assert_eq!(names, expected.into());
    assert_eq!(
        job["from"],
        json!({ "kind": "server", "name": "nas.local" })
    );
    assert_eq!(
        (&job["items"], &job["folder"]),
        (&json!(["films"]), &json!(FOLDER))
    );
    assert_eq!(
        (&job["check"], &job["done"], &job["endedAt"]),
        (&Value::Null, &Value::Null, &Value::Null)
    );
}

#[test]
fn a_repeated_request_gives_the_same_job_and_never_another_copy() {
    let world = with_two_shares();
    let request = request(&["films"]);
    let first = world.ask("start", &request).unwrap();
    assert_eq!(world.ask("start", &request).unwrap(), first);
    let mut other = request.clone();
    other["items"][0]["path"] = json!("share");
    assert_eq!(
        world.ask("start", &other).unwrap_err().code(),
        "bad_request"
    );

    let job: Uuid = first["job"].as_str().unwrap().parse().unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    world.run(job);
    world.change("dismiss", job).unwrap();
    let launched = world.host.launched.borrow().len();
    assert_eq!(world.ask("start", &request).unwrap(), first);
    assert_eq!(world.host.launched.borrow().len(), launched);
}

#[test]
fn a_drive_is_a_source_too() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let mut request = request(&["share"]);
    request["source"] = json!({ "kind": "drive", "id": "AA-BB" });
    let job = world.ask("start", &request).unwrap()["job"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.read("shared/share/photos/a"), "x");
    assert_eq!(
        world.job(job)["from"],
        json!({ "kind": "drive", "name": "Blue stick" })
    );
    request["requestId"] = json!(Uuid::now_v7());
    request["source"]["id"] = json!("CC-DD");
    assert_eq!(
        world.ask("start", &request).unwrap_err().code(),
        "not_found"
    );
}

#[test]
fn a_name_that_is_taken_stays_at_the_source() {
    let world = with_two_shares();
    world.write("shared/Films/mine", "keep");
    let job = world.ready(&["share/photos", "films"]);
    let check = &world.job(job)["check"];
    assert_eq!(
        check["left"],
        json!([{ "path": "films", "code": "name_taken" }])
    );
    assert_eq!(
        (&check["files"], &check["leftCount"]),
        (&json!(1), &json!(1))
    );
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["Films", "photos"]);
    assert_eq!(world.read("shared/Films/mine"), "keep");

    let job = world.start(&["films"]);
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("failed", "name_taken")
    );
}

#[test]
fn a_copy_that_does_not_fit_does_not_begin() {
    let world = with_two_shares();
    world.host.free.set(Some(10));
    let job = world.ready(&["films"]);
    assert_eq!(world.job(job)["check"]["fits"], false);
    assert_eq!(world.change("approve", job), Err(Error::NoSpace));
    // The person makes room.
    world.host.free.set(None);
    world.change("approve", job).unwrap();
    assert_eq!(world.job(job)["check"]["fits"], Value::Null);
}

#[test]
fn a_full_folder_ends_the_copy_and_leaves_nothing_behind() {
    let world = with_two_shares();
    let job = world.approved(&["share/photos", "films"]);
    world.on_attach(|time| {
        if time == 2 {
            Err(Error::NoSpace)
        } else {
            Ok(())
        }
    });
    world.run(job);
    let seen = world.job(job);
    assert_eq!(
        (&seen["state"], &seen["done"]),
        (&json!("failed"), &Value::Null)
    );
    assert_eq!(world.error(job), "no_space");
    assert_eq!(world.shared(), NO_NAMES);
}

#[test]
fn one_copy_runs_at_a_time() {
    let world = with_two_shares();
    let first = world.approved(&["films"]);
    let second = world.ready(&["share/photos"]);
    assert_eq!(world.change("approve", second).unwrap_err().code(), "busy");
    world.run(first);
    world.change("approve", second).unwrap();
    world.run(second);
    assert_eq!(world.state(second), "done");
}

#[test]
fn each_request_has_its_time() {
    let world = with_two_shares();
    let job = world.start(&["films"]);
    let refused = |words: &str| world.change(words, job).map_err(Error::code).err();
    for words in ["approve", "pause", "resume", "dismiss"] {
        assert_eq!(refused(words), Some("not_ready"), "{words} while checking");
    }
    world.run(job);
    for words in ["pause", "resume", "dismiss"] {
        assert_eq!(refused(words), Some("not_ready"), "{words} when ready");
    }
    world.change("approve", job).unwrap();
    assert_eq!(refused("approve"), Some("not_ready"));
    world.run(job);
    for words in ["approve", "pause", "resume", "cancel"] {
        assert_eq!(refused(words), Some("not_ready"), "{words} when done");
    }
    let unknown = world.change("approve", Uuid::now_v7()).unwrap_err();
    assert_eq!(unknown.code(), "not_found");
}

#[test]
fn maintenance_and_a_removed_folder_refuse_a_new_copy() {
    let world = with_two_shares();
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::Busy("maintenance")));
    let request = request(&["films"]);
    assert_eq!(world.ask("start", &request).unwrap_err().code(), "busy");
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Ok(()));
    world.host.removed.set(true);
    assert_eq!(
        world.ask("start", &request).unwrap_err().code(),
        "not_found"
    );
    assert!(
        world.holds("films").is_empty(),
        "no record of a refused request"
    );
}

#[test]
fn the_number_of_open_jobs_has_a_limit() {
    let world = with_two_shares();
    let first = world.start(&["films"]);
    for _ in 1..16 {
        world.start(&["films"]);
    }
    let refused = world.ask("start", &request(&["films"]));
    assert_eq!(refused.unwrap_err().code(), "too_many");
    world.change("cancel", first).unwrap();
    world.start(&["films"]);
}

#[test]
fn a_unit_that_does_not_start_leaves_the_person_the_choice() {
    let world = with_two_shares();
    let job = world.ready(&["films"]);
    world.host.launch_fails.set(true);
    assert_eq!(world.change("approve", job).unwrap_err().code(), "failed");
    assert_eq!(world.state(job), "ready");
    world.host.launch_fails.set(false);
    world.change("approve", job).unwrap();
}
