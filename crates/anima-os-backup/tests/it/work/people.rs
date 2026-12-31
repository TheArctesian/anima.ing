//! The people of the shared folders travel in the copy of the settings, and nowhere else.
use std::{fs, path::Path};

use anima_os_backup::{
    CopyId, Failure, Reason,
    answer::{Health, PeopleBack, TestState},
    work::{AdoptAsk, Answered, PeopleAsk, Shared as _, SharedFolder},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    restoring::restore,
    world::{BLUE, World},
};

const KEY: &str = "8846F7EAEE8FB117AD06BDD830B7586C";
/// Each call of restic looks for the key in the files of the backup program.
const WATCH: &str = r#"
seen() { grep -rqs 8846F7EAEE8FB117AD06BDD830B7586C "$here/../run" "$here/../persist/backup" "$here/../drives" && echo "$*" >> "$here/seen"; }
seen before "$@"
case "$*" in *" restore "*) "$restic" "$@"; ended=$?; seen after "$@"; exit $ended;; esac
case "$*" in *" dump "*) [ -e "$here/no-dump" ] && exit 1;; esac"#;

fn record(folders: &[Uuid]) -> Value {
    let folders: Vec<_> = folders
        .iter()
        .map(|id| json!({"id": id, "right": "write"}))
        .collect();
    json!({"schema": 1, "home": null, "changes": [], "people": [
        {"id": Uuid::now_v7(), "name": "Anna", "slot": 1, "key": KEY, "folders": folders}]})
}

/// A server with people. The folder has a file that a person made.
fn server(test: &str) -> Option<(World, SharedFolder)> {
    let world = World::new(test, WATCH)?;
    let photos = world.folder("Photos", &[("a", "sand"), ("b", "sea")]);
    write(&world, &record(&[photos.id]).to_string());
    Some((world, photos))
}

fn write(world: &World, text: &str) {
    fs::write(&world.paths.people, text).unwrap();
}

fn copy(world: &World, thing: &str, place: Uuid) -> CopyId {
    world
        .run(thing, place)
        .unwrap()
        .runs
        .remove(0)
        .copy
        .unwrap()
}

fn bring(world: &World, copy: &CopyId, job: Option<Uuid>) -> Result<Answered<PeopleBack>, Failure> {
    let ask = PeopleAsk {
        copy: copy.clone(),
        job,
    };
    world.with(|backup| backup.restore_people(&ask))
}

fn done(state: &str) -> Value {
    json!({"id": null, "state": state})
}

/// The pairs of the last request, as text.
fn pairs(world: &World) -> Vec<(String, String)> {
    let asked = world.asked.lock().unwrap();
    let folders = asked.last().unwrap()["folders"].as_array().unwrap().clone();
    let text = |pair: &Value, name: &str| pair[name].as_str().unwrap().to_owned();
    folders
        .iter()
        .map(|pair| (text(pair, "from"), text(pair, "to")))
        .collect()
}

#[test]
fn the_keys_are_only_inside_the_encrypted_copy() {
    let Some((world, photos)) = server("people in a copy") else {
        return;
    };
    let (place, _) = world.ready_place();
    let settings = copy(&world, "server", place);
    let files = copy(&world, &format!("folder:{}", photos.id), place);
    assert_eq!(world.state(), Health::Ok);

    let list = |copy: &CopyId, path: &str| world.with(|backup| backup.files((copy, path), 0));
    let names: Vec<_> = list(&settings, "/")
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, ["settings.json"]);
    let hidden = world.paths.people.to_str().unwrap().to_owned();
    for path in [
        &hidden,
        "/../people.json",
        "/anima-sharing/people.json",
        "/people.json",
    ] {
        assert!(list(&settings, path).is_err(), "{path}");
        assert!(
            restore(&world, &settings, "server", Some(path)).is_err(),
            "{path}"
        );
    }
    let back = restore(&world, &settings, "server", None).unwrap();
    assert_eq!(back.files, 1);
    restore(&world, &files, &format!("folder:{}", photos.id), None).unwrap();
    assert!(world.asked.lock().unwrap().is_empty(), "files bring nobody");

    let tested = world.with(|backup| backup.test(place, None)).unwrap();
    let Answered::Done(tested) = tested else {
        panic!("{tested:?}")
    };
    assert_eq!(tested.place.test.state, TestState::FilesChecked);
    *world.answer.lock().unwrap() = done("no_network");
    bring(&world, &settings, None).unwrap();

    for folder in ["run", "persist/backup", "persist/jobs", "drives", "folders"] {
        assert!(!world.holds(folder, KEY), "the key is in {folder}");
    }
    assert!(!world.arguments().contains(KEY));
    let seen = fs::read_to_string(world.root.join("bin/seen"));
    assert!(seen.is_err(), "{seen:?}");
    // The search itself finds the key where it is.
    assert!(world.holds("persist/anima-sharing", KEY));
}

#[test]
fn people_open_only_the_folders_that_came_back() {
    let Some((old, photos)) = server("people on a new server") else {
        return;
    };
    let cinema = old.folder("Films", &[("c", "c")]);
    let whole = record(&[photos.id, cinema.id]);
    write(&old, &whole.to_string());
    let (place, key) = old.ready_place();
    let settings = copy(&old, "server", place);
    let thing = format!("folder:{}", photos.id);
    let files = copy(&old, &thing, place);

    let new = World::new("people on a new server", WATCH).unwrap();
    new.take_drive(&old);
    new.with(|backup| {
        backup.adopt(&AdoptAsk {
            file_system: BLUE.into(),
            name: None,
            recovery_key: key.clone(),
        })
    })
    .unwrap();
    *new.answer.lock().unwrap() = done("no_network");
    // One with the same name, and one that holds a single file of the old one.
    new.folder("Photos", &[]);
    restore(&new, &files, &thing, Some("/a")).unwrap();
    bring(&new, &settings, None).unwrap();
    assert_eq!(pairs(&new), []);

    let origin = |to: Uuid| vec![(photos.id.to_string(), to.to_string())];
    let first = restore(&new, &files, &thing, None).unwrap().folder.unwrap();
    bring(&new, &settings, None).unwrap();
    assert_eq!(pairs(&new), origin(first.id));
    let second = restore(&new, &files, &thing, Some("/"))
        .unwrap()
        .folder
        .unwrap();
    bring(&new, &settings, None).unwrap();
    assert_eq!(pairs(&new), origin(second.id), "the newest counts");

    let present = json!({"present": 0, "people": [{"name": "Anna", "folders": [
        {"from": photos.id, "right": "write", "to": second.id},
        {"from": cinema.id, "right": "read", "to": null}]}]});
    *new.answer.lock().unwrap() = present;
    let shown = new.with(|backup| backup.people(&settings)).unwrap();
    let folders = &shown.people[0].folders;
    assert_eq!(folders[0].name.as_deref(), Some("Photos"));
    assert_eq!(folders[0].folder.as_ref().unwrap().name, second.name);
    assert_eq!(folders[1].name.as_deref(), Some("Films"));
    assert_eq!((&folders[1].folder, shown.present), (&None, 0));
    assert!(!serde_json::to_string(&shown).unwrap().contains(KEY));
    let asked = new.asked.lock().unwrap().last().unwrap().clone();
    assert_eq!(
        (&asked["action"], &asked["record"]),
        (&json!("preview-people"), &json!(whole.to_string()))
    );
    assert_eq!(asked.get("requestId"), None);

    *new.answer.lock().unwrap() = done("no_network");
    new.change_folder(&second.name, |folder| folder.removed = Some(json!({})));
    bring(&new, &settings, None).unwrap();
    assert_eq!(pairs(&new), origin(first.id), "not one in Removed");
    new.erase(first.id).unwrap();
    bring(&new, &settings, None).unwrap();
    assert_eq!(pairs(&new), []);
}

#[test]
fn a_second_call_of_the_same_job_brings_nobody_twice() {
    let Some((world, _)) = server("people two times") else {
        return;
    };
    let (place, _) = world.ready_place();
    let settings = copy(&world, "server", place);
    let failed = bring(&world, &settings, Some(Uuid::now_v7()));
    assert_eq!(failed.unwrap_err().reason, Reason::NeedsPerson);

    *world.answer.lock().unwrap() = done("off");
    let job = Uuid::now_v7();
    let Answered::Done(back) = bring(&world, &settings, Some(job)).unwrap() else {
        panic!("the job is new")
    };
    assert_eq!((back.job, &*back.state), (job, "off"));
    let asked = world.asked.lock().unwrap().last().unwrap().clone();
    assert_eq!(asked["action"], "restore-people");
    assert_eq!(asked["requestId"], json!(job));
    let calls = world.asked.lock().unwrap().len();
    let again = bring(&world, &settings, Some(job)).unwrap();
    assert!(matches!(again, Answered::Same(_)));
    assert_eq!(world.asked.lock().unwrap().len(), calls);
}

#[test]
fn a_copy_without_people_is_as_before() {
    let Some((world, photos)) = server("copies without people") else {
        return;
    };
    fs::remove_file(&world.paths.people).unwrap();
    let parts = || {
        let thing = "server".parse().unwrap();
        let mut plan = world.with(|backup| backup.plan(Some(&thing))).unwrap();
        plan.things.remove(0).parts.len()
    };
    assert_eq!(parts(), 1);
    let (place, _) = world.ready_place();
    let settings = copy(&world, "server", place);
    let files = copy(&world, &format!("folder:{}", photos.id), place);
    assert_eq!(world.state(), Health::Ok);
    world.with(|backup| backup.test(place, None)).unwrap();
    assert_eq!(restore(&world, &settings, "server", None).unwrap().files, 1);
    for copy in [&settings, &files] {
        let refused = world.with(|backup| backup.people(copy)).unwrap_err();
        assert_eq!(refused.reason, Reason::BadRequest);
        assert!(bring(&world, copy, None).is_err());
    }
    write(&world, &record(&[]).to_string());
    assert_eq!(parts(), 2);
    assert!(world.asked.lock().unwrap().is_empty());
}

#[test]
fn a_record_that_is_no_text_or_endless_is_not_passed_on() {
    let Some((world, _)) = server("damaged people") else {
        return;
    };
    let (place, _) = world.ready_place();
    *world.answer.lock().unwrap() = done("off");
    let long = format!("\"{}\"", "a".repeat(4 << 20));
    for wrong in [&b"\"\xff\""[..], long.as_bytes()] {
        fs::write(&world.paths.people, wrong).unwrap();
        let settings = copy(&world, "server", place);
        assert!(bring(&world, &settings, None).is_err());
        assert!(world.with(|backup| backup.people(&settings)).is_err());
        assert!(world.asked.lock().unwrap().is_empty());
    }
}

#[test]
fn the_monthly_test_reads_the_people() {
    let Some((world, _)) = server("test of people") else {
        return;
    };
    let (place, _) = world.ready_place();
    copy(&world, "server", place);
    let broken = world.root.join("bin/no-dump");
    fs::write(&broken, "").unwrap();
    assert!(world.with(|backup| backup.test(place, None)).is_err());
    fs::remove_file(broken).unwrap();
    world.with(|backup| backup.test(place, None)).unwrap();
}

#[test]
fn a_record_that_cannot_be_read_makes_the_copy_incomplete() {
    let Some((world, _)) = server("unreadable people") else {
        return;
    };
    let (place, _) = world.ready_place();
    // Something else has the name of its directory.
    let folder = world.paths.people.parent().unwrap();
    fs::remove_dir_all(folder).unwrap();
    fs::write(folder, "").unwrap();
    let failed = world.run("server", place).unwrap_err();
    assert_eq!(failed.reason, Reason::Incomplete);
    assert!(!Path::new(&world.paths.people).exists());
}
