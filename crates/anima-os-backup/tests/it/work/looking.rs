//! What a person sees: the copies at places that do not all answer, the recent restores, the clock.
use std::{fs, os::unix::fs::symlink, sync::atomic::Ordering};

use anima_os_backup::{
    Reason,
    answer::{Health, Unreachable},
    work::{AdoptAsk, Shared as _},
};
use chrono::TimeDelta;

use super::{
    locks::restic,
    restoring::restore,
    world::{BLUE, World},
};

const RED: &str = "11111111-0b7e-4a55-9d0c-6e2f1b8a7d43";

#[test]
fn a_place_that_does_not_open_hides_only_its_own_copies() {
    let Some(old) = World::new("one bad place", "") else {
        return;
    };
    let (place, key) = old.ready_place();
    old.run("server", place).unwrap();
    let new = World::new("own place", "").unwrap();
    new.take_drive(&old);
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: None,
        recovery_key: key,
    };
    let locked = new.with(|backup| backup.adopt(&ask)).unwrap().place.id;
    new.new_drive(RED);
    new.plug(RED);
    let own = new.ready_place_on(RED).0;
    new.run("server", own).unwrap();
    // A restart takes the typed key of the earlier server.
    fs::remove_dir_all(new.paths.volatile.join("keys")).unwrap();

    let listed = new.copies();
    let places: Vec<_> = listed.copies.iter().map(|copy| copy.place).collect();
    assert_eq!(places, [own]);
    let unreachable = Unreachable {
        place: locked,
        reason: Reason::NeedsPerson,
    };
    assert_eq!(listed.unreachable, [unreachable]);
    assert_eq!(listed.away, Vec::<uuid::Uuid>::new());
    let copy = &listed.copies[0].copy;
    new.with(|backup| backup.files((copy, "/"), 0)).unwrap();
    restore(&new, copy, "server", None).unwrap();
    let unknown = "ab".repeat(32).parse().unwrap();
    let failure = new.with(|backup| backup.files((&unknown, "/"), 0));
    assert_eq!(failure.unwrap_err().reason, Reason::NeedsPerson);

    new.unplug(BLUE);
    let listed = new.copies();
    assert_eq!(listed.away, [locked]);
    assert_eq!(listed.unreachable[0].reason, Reason::TargetAway);
}

#[test]
fn copies_have_names_and_the_newest_of_each_thing_can_be_asked() {
    let Some(old) = World::new("names", "") else {
        return;
    };
    let photos = old.folder("Photos", &[("a", "a")]);
    let films = old.folder("Films", &[("b", "b")]);
    let (place, key) = old.ready_place();
    for thing in [&photos.id, &films.id, &photos.id] {
        old.run(&format!("folder:{thing}"), place).unwrap();
    }
    // The settings are copied later, so only the record of the old server names the films.
    old.erase(films.id).unwrap();
    old.run("server", place).unwrap();
    let names = |world: &World, newest| {
        let listed = world.with(|backup| backup.copies(None, newest)).unwrap();
        let mut names: Vec<_> = listed.copies.into_iter().map(|copy| copy.name).collect();
        names.sort();
        names
    };
    let expect =
        |names: &[&str]| -> Vec<_> { names.iter().map(|name| Some((*name).to_owned())).collect() };
    assert_eq!(
        names(&old, false),
        expect(&["Films", "Photos", "Photos", "Server settings"])
    );
    let newest = expect(&["Films", "Photos", "Server settings"]);
    assert_eq!(names(&old, true), newest);
    let photos = format!("folder:{}", photos.id).parse().unwrap();
    let all = old
        .with(|backup| backup.copies(Some(&photos), false))
        .unwrap();
    let one = old
        .with(|backup| backup.copies(Some(&photos), true))
        .unwrap();
    assert_eq!(one.copies, all.copies[..1]);

    // A server that never knew the folders reads the settings beside their copies.
    let new = World::new("replacement", "").unwrap();
    new.take_drive(&old);
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: None,
        recovery_key: key,
    };
    new.with(|backup| backup.adopt(&ask)).unwrap();
    let mut known = expect(&["Photos", "Server settings"]);
    known.insert(0, None);
    assert_eq!(names(&new, true), known);
}

#[test]
fn settings_that_are_a_link_or_too_large_are_not_read() {
    let Some(old) = World::new("hostile settings", "") else {
        return;
    };
    let (place, key) = old.ready_place();
    old.run("server", place).unwrap();
    let stolen = r#"{"version":1,"name":"stolen","timeZone":null,"folders":[],"places":[],"at":"03:00","apps":null}"#;
    let outside = old.root.join("outside.json");
    fs::write(&outside, stolen).unwrap();
    let files = old.root.join("evil/files");
    fs::create_dir_all(&files).unwrap();
    let settings = files.join("settings.json");
    let add = || {
        let made = restic(&old, place)
            .args(["backup", "--tag", "server"])
            .arg(&files)
            .status();
        assert!(made.unwrap().success());
    };
    let new = World::new("replacement", "").unwrap();
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: None,
        recovery_key: key,
    };
    let server = || {
        new.take_drive(&old);
        let adopted = new.with(|backup| backup.adopt(&ask)).unwrap();
        old.take_drive(&new);
        adopted.server.map(|server| server.name)
    };
    assert_eq!(server().as_deref(), Some("attic"));
    symlink(&outside, &settings).unwrap();
    add();
    assert_eq!(server(), None, "a link");
    fs::remove_file(&settings).unwrap();
    fs::write(&settings, format!("{stolen}{}", "\n".repeat(1024 * 1024))).unwrap();
    add();
    assert_eq!(server(), None, "too large");
    fs::write(&settings, stolen).unwrap();
    add();
    assert_eq!(
        server().as_deref(),
        Some("stolen"),
        "the same as a small file"
    );
    let volatile: Vec<_> = fs::read_dir(&new.paths.volatile).unwrap().collect();
    assert!(volatile.iter().all(|entry| {
        let name = entry.as_ref().unwrap().file_name();
        !name.to_string_lossy().contains("settings")
    }));
}

#[test]
fn a_clock_behind_the_records_is_a_problem_with_its_own_reason() {
    let Some(world) = World::new("clock behind", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    world.with(|backup| backup.run_due()).unwrap();
    world.with(|backup| backup.test(place, None)).unwrap();
    assert_eq!(world.state(), Health::Ok);
    world.later(TimeDelta::days(-400));
    world.clock_set.store(false, Ordering::Relaxed);
    assert_eq!(world.with(|backup| backup.run_due()).unwrap().runs, []);
    let status = world.with(|backup| backup.status()).unwrap();
    assert_eq!(status.state, Health::Failed);
    assert_eq!(status.things[0].reason, Some(Reason::ClockBehind));
    assert_eq!(status.schedule.next_at, None);

    // The network confirms the time, so the records were wrong.
    world.clock_set.store(true, Ordering::Relaxed);
    let status = world.with(|backup| backup.status()).unwrap();
    let place = &status.places[0];
    assert_eq!(
        (place.last_copy_at, place.test.at, place.drive.seen_at),
        (None, None, None)
    );
    assert_eq!(status.things[0].copied_at, None);
    assert_eq!(world.with(|backup| backup.run_due()).unwrap().runs.len(), 1);
    // The time of the last test is not known, so it does not count.
    assert_eq!(world.state(), Health::NotTested);
    world.with(|backup| backup.test_due()).unwrap();
    assert_eq!(world.state(), Health::Ok);
}

#[test]
fn the_status_names_the_last_restores() {
    let Some(world) = World::new("recent restores", "") else {
        return;
    };
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    let copy = |thing: &str| {
        world
            .run(thing, place)
            .unwrap()
            .runs
            .remove(0)
            .copy
            .unwrap()
    };
    let (folder, server) = (copy(&thing), copy("server"));
    let restored = || world.with(|backup| backup.status()).unwrap().restored;
    assert_eq!(restored(), []);
    let first = restore(&world, &folder, &thing, None).unwrap();
    let second = restore(&world, &server, "server", None).unwrap();
    let seen = restored();
    let made = first.folder.unwrap();
    assert_eq!((seen[1].job, seen[1].folder), (first.job, Some(made.id)));
    assert_eq!(
        (&seen[1].name, &seen[1].path),
        (&Some(made.name), &first.path)
    );
    assert_eq!(
        (seen[0].job, seen[0].folder, &seen[0].path),
        (second.job, None, &second.path)
    );
    assert_eq!(
        (first.files, second.files),
        (1, 1),
        "files only, no folders"
    );

    world.erase(made.id).unwrap();
    fs::remove_dir_all(&second.path).unwrap();
    assert_eq!(restored(), [], "a person erased them");
    // Only the last 20 stay in the record.
    let record = world.paths.state.join("state.json");
    let mut state: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    let old = state["restored"][0].clone();
    state["restored"] = vec![old; 20].into();
    fs::write(&record, state.to_string()).unwrap();
    let last = restore(&world, &server, "server", None).unwrap();
    let state: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    assert_eq!(state["restored"].as_array().unwrap().len(), 20);
    assert_eq!(state["restored"][0]["job"], last.job.to_string());
}
