//! Everything at the top of a drive.
use std::fs;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::{NO_NAMES, World, request};

fn start(world: &World, skip: &[&str]) -> Uuid {
    let mut request = request(&[""]);
    request["source"] = json!({ "kind": "drive", "id": "AA-BB" });
    request["items"][0]["skip"] = json!(skip);
    let answer = world.ask("start", &request).unwrap();
    answer["job"].as_str().unwrap().parse().unwrap()
}

fn world() -> World {
    let world = World::new();
    for path in [
        "Films/old/film",
        "Films/new",
        "Music/song",
        "letter.txt",
        "note",
    ] {
        world.write(&format!("source/{path}"), path);
    }
    world
}

fn left(job: &Value) -> Vec<(&str, &str)> {
    let left = job["check"]["left"].as_array().unwrap().iter();
    let mut left: Vec<_> = left
        .map(|left| {
            (
                left["path"].as_str().unwrap(),
                left["code"].as_str().unwrap(),
            )
        })
        .collect();
    left.sort_unstable();
    left
}

#[test]
fn each_entry_of_a_drive_lands_under_its_own_name() {
    let world = world();
    for system in [
        "System Volume Information",
        "$RECYCLE.BIN",
        "lost+found",
        ".Trash-1000",
    ] {
        world.write(&format!("source/{system}/x"), "x");
    }
    world.write("source/Music/lost+found/kept", "x");
    let job = start(&world, &["Films/old", "note"]);
    world.run(job);
    let seen = world.job(job);
    assert_eq!(
        (&seen["state"], &seen["items"]),
        (&json!("ready"), &json!([""]))
    );
    assert_eq!(seen["skipped"], json!(["Films/old", "note"]));
    let expected = [
        ("$RECYCLE.BIN", "system"),
        (".Trash-1000", "system"),
        ("System Volume Information", "system"),
        ("lost+found", "system"),
    ];
    assert_eq!(left(&seen), expected);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
    assert_eq!(world.shared(), ["Films", "Music", "letter.txt"]);
    assert_eq!(world.read("shared/letter.txt"), "letter.txt");
    assert!(!world.path("shared/Films/old").exists());
    assert!(world.path("shared/Music/lost+found/kept").exists());
}

#[test]
fn taken_names_stay_at_the_drive() {
    let world = world();
    world.write("shared/films/mine", "keep");
    world.write("source/LETTER.TXT", "twin");
    // The part to leave out is inside a name that does not come at all.
    let job = start(&world, &["Films/old"]);
    world.run(job);
    let expected = [("Films", "name_taken"), ("letter.txt", "name_taken")];
    assert_eq!(left(&world.job(job)), expected);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
    assert_eq!(world.shared(), ["LETTER.TXT", "Music", "films", "note"]);
    assert_eq!(world.read("shared/films/mine"), "keep");

    let again = start(&world, &[]);
    world.run(again);
    assert_eq!(
        (&*world.state(again), &*world.error(again)),
        ("failed", "name_taken")
    );
}

#[test]
fn a_name_that_is_taken_during_the_copy_is_not_replaced() {
    let world = world();
    let job = start(&world, &[]);
    world.run(job);
    world.change("approve", job).unwrap();
    world.write("shared/note", "mine");
    world.run(job);
    assert_eq!(world.state(job), "ready");
    assert!(left(&world.job(job)).contains(&("note", "name_taken")));
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
    assert_eq!(world.read("shared/note"), "mine");
    assert_eq!(world.shared(), ["Films", "Music", "letter.txt", "note"]);
}

#[test]
fn placing_goes_on_after_a_stop_between_two_names() {
    let world = world();
    let job = start(&world, &[]);
    world.run(job);
    world.change("approve", job).unwrap();
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let staged = root.join(format!("shared/.anima-bring-{job}/0/note"));
        fs::rename(staged, root.join("shared/note")).unwrap();
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["Films", "Music", "letter.txt", "note"]);
}

#[test]
fn the_list_of_shares_is_no_choice() {
    let world = world();
    let refused = world.ask("start", &request(&[""])).unwrap_err();
    assert_eq!(refused.code(), "bad_path");
    let job = world.ready(&["Films"]);
    assert_eq!(world.job(job)["skipped"], json!([]));
    assert_eq!(world.shared(), NO_NAMES);
}
