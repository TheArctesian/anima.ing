//! A source that is not what it was at the check.
use std::{fs, os::unix::fs::symlink};

use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_FILES, NO_NAMES, World, request};

/// The job waits for the person again, and nothing has a name in the shared folder.
#[track_caller]
fn asks_again(world: &World, job: Uuid) {
    let found = world.job(job);
    assert_eq!(found["state"], "ready", "{found}");
    assert_eq!(found["error"], json!(null), "{found}");
    let names = world.shared();
    let private = |name: &String| name.starts_with(".anima-bring-");
    assert!(names.iter().all(private), "{names:?}");
}

#[test]
fn fewer_files_than_the_check_are_not_done() {
    let world = World::new();
    for name in 0..50 {
        world.write(&format!("source/share/photos/sub/{name}"), "x");
    }
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    fs::remove_dir_all(world.path("source/share/photos/sub")).unwrap();
    fs::create_dir(world.path("source/share/photos/sub")).unwrap();
    world.run(job);
    asks_again(&world, job);
    let found = world.job(job);
    let before = json!({ "files": 51, "bytes": 51, "leftCount": 0 });
    assert_eq!(
        (&found["changed"], &found["check"]["files"]),
        (&before, &json!(1))
    );
    // It does not go on by itself.
    world.run(job);
    asks_again(&world, job);

    world.change("approve", job).unwrap();
    world.run(job);
    let found = world.job(job);
    assert_eq!(
        (&found["state"], &found["changed"]),
        (&json!("done"), &json!(null))
    );
    assert_eq!(world.read("shared/photos/a"), "x");
}

#[test]
fn a_share_that_comes_back_empty_is_not_done() {
    let world = World::new();
    world.write("source/share/a", "x");
    let job = world.approved(&["share"]);
    fs::remove_file(world.path("source/share/a")).unwrap();
    world.run(job);
    asks_again(&world, job);
    assert_eq!(world.job(job)["check"]["files"], 0);
}

#[test]
fn a_choice_that_is_gone_is_named_and_the_others_can_come() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    world.write("source/share/films/b", "x");
    let job = world.approved(&["share/photos", "share/films"]);
    fs::remove_dir_all(world.path("source/share/films")).unwrap();
    world.run(job);
    asks_again(&world, job);
    let left = json!([{ "path": "share/films", "code": "not_found" }]);
    assert_eq!(world.job(job)["check"]["left"], left);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["photos"]);
}

#[test]
fn a_job_with_nothing_left_to_bring_does_not_end_as_done() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    fs::remove_dir_all(world.path("source/share/photos")).unwrap();
    world.run(job);
    asks_again(&world, job);
    world.change("approve", job).unwrap();
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("ready".into(), "not_found".into()));
}

#[test]
fn equal_numbers_of_other_files_are_not_done() {
    let world = World::new();
    for name in ["a", "wedding"] {
        world.write(&format!("source/share/photos/{name}"), "x");
    }
    let folder = world.path("source/share/photos");
    symlink("/etc", folder.join("link")).unwrap();
    let job = world.approved(&["share/photos"]);
    fs::remove_file(folder.join("link")).unwrap();
    fs::rename(folder.join("wedding"), folder.join("wed\nding")).unwrap();
    fs::write(folder.join("b"), "x").unwrap();
    world.run(job);
    asks_again(&world, job);
    let left = &world.job(job)["check"]["left"];
    assert_eq!(
        left,
        &json!([{ "path": "share/photos/wed\nding", "code": "bad_path" }])
    );
}

#[test]
fn a_file_with_another_name_takes_the_old_one_out() {
    let world = World::new();
    for name in ["a", "b", "deep/c"] {
        world.write(&format!("source/share/photos/{name}"), "x");
    }
    let folder = world.path("source/share/photos");
    let job = world.approved(&["share/photos"]);
    // The first pass copies them all, and then a link makes it ask again.
    symlink("/etc", folder.join("link")).unwrap();
    world.run(job);
    asks_again(&world, job);
    // The same numbers, with other names.
    fs::rename(folder.join("a"), folder.join("z")).unwrap();
    fs::rename(folder.join("deep"), folder.join("deeper")).unwrap();
    world.change("approve", job).unwrap();
    world.run(job);
    asks_again(&world, job);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    let names = fs::read_dir(world.path("shared/photos")).unwrap();
    let mut names: Vec<_> = names.map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["b", "deeper", "z"]);
}

#[test]
fn a_file_and_a_folder_can_change_places() {
    let world = World::new();
    world.write("source/share/photos/one", "x");
    world.write("source/share/photos/two/deep", "x");
    let folder = world.path("source/share/photos");
    let job = world.approved(&["share/photos"]);
    symlink("/etc", folder.join("link")).unwrap();
    world.run(job);
    fs::rename(folder.join("one"), folder.join("other")).unwrap();
    fs::rename(folder.join("two"), folder.join("one")).unwrap();
    fs::rename(folder.join("other"), folder.join("two")).unwrap();
    for _ in 0..2 {
        world.change("approve", job).unwrap();
        world.run(job);
    }
    assert_eq!(world.state(job), "done", "{}", world.job(job));
    assert_eq!(world.read("shared/photos/one/deep"), "x");
    assert_eq!(world.read("shared/photos/two"), "x");
}

fn without_the_private_part(world: &World) -> Uuid {
    world.write("source/share/photos/a", "x");
    world.write("source/share/photos/private/letter", "PLANTED-LETTER");
    let mut asked = request(&["share/photos"]);
    asked["items"][0]["skip"] = json!(["share/photos/private"]);
    let answer = world.ask("start", &asked).unwrap();
    let job = answer["job"].as_str().unwrap().parse().unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    job
}

#[test]
fn a_part_that_was_left_out_does_not_come_under_another_name() {
    let world = World::new();
    let job = without_the_private_part(&world);
    let folder = world.path("source/share/photos");
    fs::rename(folder.join("private"), folder.join("private 2")).unwrap();
    world.run(job);
    asks_again(&world, job);
    assert_eq!(world.holds("PLANTED-LETTER"), NO_FILES);
    let check = &world.job(job)["check"];
    let gone = json!([{ "code": "part_not_found", "path": "share/photos/private" }]);
    assert_eq!(check["warnings"], gone);
    assert_eq!(check["files"], 2);

    // The person saw it and wants it so.
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(
        world.read("shared/photos/private 2/letter"),
        "PLANTED-LETTER"
    );
}

#[test]
fn another_kind_of_letters_does_not_hide_that_a_part_is_gone() {
    let world = World::new();
    let job = without_the_private_part(&world);
    let folder = world.path("source/share/photos");
    fs::rename(folder.join("private"), folder.join("Private")).unwrap();
    world.run(job);
    asks_again(&world, job);
    assert_eq!(world.holds("PLANTED-LETTER"), NO_FILES);
}

#[test]
fn a_new_link_after_the_check_asks_once() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    let job = world.approved(&["one/a"]);
    symlink("/etc", world.path("source/one/a/new")).unwrap();
    world.run(job);
    asks_again(&world, job);
    let left = json!([{ "path": "one/a/new", "code": "link" }]);
    assert_eq!(world.job(job)["check"]["left"], left);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn the_next_approve_copies_only_the_rest() {
    use std::os::unix::fs::MetadataExt as _;
    let world = World::new();
    world.write("source/one/a/f", "x");
    let job = world.approved(&["one/a"]);
    world.write("source/one/a/g", "y");
    world.run(job);
    asks_again(&world, job);
    let staged = world.path(&format!("shared/.anima-bring-{job}/0/f"));
    let before = fs::metadata(staged).unwrap().ino();
    // All is here already, so a full drive does not matter.
    world.host.free.set(Some(0));
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    let after = fs::metadata(world.path("shared/a/f")).unwrap().ino();
    assert_eq!(before, after);
}

#[test]
fn a_drive_that_was_not_closed_well_is_named() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    world.host.unclean.set(true);
    let job = world.ready(&["one/a"]);
    let warnings = json!([{ "code": "not_closed_well" }]);
    assert_eq!(world.job(job)["check"]["warnings"], warnings);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_drive_that_was_pulled_out_since_the_check_asks_again() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    let job = world.approved(&["one/a"]);
    world.host.unclean.set(true);
    world.run(job);
    asks_again(&world, job);
}

#[test]
fn another_link_in_the_place_of_one_asks_again() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    symlink("/etc", world.path("source/one/a/old")).unwrap();
    let job = world.approved(&["one/a"]);
    fs::rename(
        world.path("source/one/a/old"),
        world.path("source/one/a/new"),
    )
    .unwrap();
    world.run(job);
    asks_again(&world, job);
}

#[test]
fn a_part_deep_inside_is_missed_too_and_its_return_asks_again() {
    let world = World::new();
    world.write("source/share/photos/year/a", "x");
    world.write("source/share/photos/year/private/letter", "PLANTED-LETTER");
    let mut asked = request(&["share/photos"]);
    asked["items"][0]["skip"] = json!(["share/photos/year/private"]);
    let answer = world.ask("start", &asked).unwrap();
    let job = answer["job"].as_str().unwrap().parse().unwrap();
    world.run(job);
    world.change("approve", job).unwrap();
    let year = world.path("source/share/photos/year");
    fs::rename(year.join("private"), year.join("other")).unwrap();
    world.run(job);
    asks_again(&world, job);
    assert_eq!(world.holds("PLANTED-LETTER"), NO_FILES);

    fs::create_dir(year.join("private")).unwrap();
    world.change("approve", job).unwrap();
    world.run(job);
    asks_again(&world, job);
    assert_eq!(world.job(job)["check"]["warnings"], json!([]));
}

#[test]
fn a_copy_that_lost_a_file_here_gets_no_name() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    world.write("source/two/b/g", "x");
    let job = world.approved(&["one/a", "two/b"]);
    let staged = world.path(&format!("shared/.anima-bring-{job}/0/f"));
    world.on_attach(move |time| {
        if time == 2 {
            fs::remove_file(&staged).unwrap();
        }
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "failed");
    assert_eq!(world.shared(), NO_NAMES);
}
