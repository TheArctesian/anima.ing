use std::{collections::BTreeSet, fs, sync::atomic::Ordering};

use anima_os_backup::{
    Reason,
    answer::{Health, WhyNot},
    work::{Answered, RunAsk},
};
use chrono::TimeDelta;
use uuid::Uuid;

use super::world::World;

#[test]
fn the_nightly_run_copies_all_that_is_due_once() {
    let Some(world) = World::new("nightly run", "") else {
        return;
    };
    let photos = world.folder("Photos", &[("2026/beach.jpg", "sand"), ("list.txt", "one")]);
    let (place, _) = world.ready_place();
    assert_eq!(world.state(), Health::Waiting);
    let runs = world.with(|backup| backup.run_due()).unwrap().runs;
    let things: Vec<_> = runs.iter().map(|run| run.thing.to_string()).collect();
    assert_eq!(
        things,
        ["server".to_owned(), format!("folder:{}", photos.id)]
    );
    assert!(
        runs.iter()
            .all(|run| run.reason.is_none() && run.job.is_some()),
        "{runs:?}"
    );
    assert_eq!((world.state(), world.points()), (Health::Ok, 0));
    assert_eq!(world.with(|backup| backup.run_due()).unwrap().runs, []);

    world.later(TimeDelta::days(1));
    let next = world.with(|backup| backup.run_due()).unwrap().runs;
    assert_eq!(next.len(), 2);
    let copies = world.copies().copies;
    assert!(
        copies
            .iter()
            .all(|copy| copy.complete && !copy.asked && copy.place == place)
    );
    assert_eq!(copies.len(), 4);

    let copy = &copies
        .iter()
        .find(|copy| copy.thing.folder().is_some())
        .unwrap()
        .copy;
    let files = |path: &str| world.with(|backup| backup.files((copy, path), 0));
    let names = |path: &str| -> Vec<_> {
        files(path)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| entry.path)
            .collect()
    };
    assert_eq!(names("/"), ["/2026", "/list.txt"]);
    assert_eq!(names("/2026"), ["/2026/beach.jpg"]);
    for bad in ["/..", "2026", "/2026/../..", "/none"] {
        assert_eq!(files(bad).unwrap_err().reason, Reason::BadRequest, "{bad}");
    }
}

#[test]
fn what_is_not_copied_is_always_listed() {
    let Some(world) = World::new("not covered", "") else {
        return;
    };
    let plan = world.with(|backup| backup.plan(None)).unwrap();
    let kinds: Vec<_> = plan
        .not_covered
        .iter()
        .map(|gap| format!("{:?}", gap.kind))
        .collect();
    assert_eq!(kinds, ["Apps", "Workspaces"]);
    let status = world.with(|backup| backup.status()).unwrap();
    assert_eq!(
        status.not_covered[0].names, None,
        "the server has not looked yet"
    );
    world.with(|backup| backup.run_due()).unwrap();
    let status = world.with(|backup| backup.status()).unwrap();
    assert_eq!(status.not_covered[0].names, Some(vec!["jellyfin".into()]));
    assert_eq!(status.not_covered[0].why, WhyNot::NotBackedUpYet);
}

#[test]
fn a_folder_with_separate_volumes_makes_an_incomplete_copy() {
    let Some(world) = World::new("nested volumes", "") else {
        return;
    };
    let photos = world.folder("Photos", &[("a", "a")]);
    let (place, _) = world.ready_place();
    world.nested.store(true, Ordering::Relaxed);
    let thing = format!("folder:{}", photos.id);
    assert_eq!(
        world.run(&thing, place).unwrap_err().reason,
        Reason::Incomplete
    );
    let copies = world.copies().copies;
    assert_eq!(copies.len(), 1);
    assert!(!copies[0].complete);
    world.run("server", place).unwrap();
    assert_eq!(world.state(), Health::Incomplete);
}

#[test]
fn the_same_job_is_done_once() {
    let Some(world) = World::new("same job", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    let job = Uuid::now_v7();
    let ask = |thing: &str| RunAsk {
        thing: thing.parse().unwrap(),
        place,
        job: Some(job),
    };
    let run = |thing: &str| world.with(|backup| backup.run(&ask(thing)));
    assert!(matches!(run("server").unwrap(), Answered::Done(_)));
    let Answered::Same(same) = run("server").unwrap() else {
        panic!("the work ran twice");
    };
    assert_eq!(same.job, job);
    assert_eq!(world.copies().copies.len(), 1);

    let photos = world.folder("Photos", &[]);
    let other = run(&format!("folder:{}", photos.id));
    assert_eq!(other.unwrap_err().reason, Reason::BadRequest);
}

#[test]
fn the_settings_of_the_server_hold_no_secret() {
    let Some(world) = World::new("server settings", "") else {
        return;
    };
    // One secret of each kind, where a careless copy of a folder or a file would find it.
    let planted = [
        "PLANTED-administrator-hash",
        "PLANTED-device-identity",
        "PLANTED-link-key",
        "PLANTED-hub-token",
        "PLANTED-drive-password",
    ];
    for secret in planted {
        fs::write(world.root.join("persist").join(secret), secret).unwrap();
        fs::create_dir_all(world.paths.state.join("keys")).unwrap();
        fs::write(world.paths.state.join("keys").join(secret), secret).unwrap();
        fs::write(world.root.join("run").join(secret), secret).unwrap();
    }
    world.folder("Photos", &[]);
    let (place, recovery) = world.ready_place();
    let run = world.run("server", place).unwrap().runs.remove(0);
    let password = world.paths.state.join(format!("keys/{place}.password"));
    let password = fs::read_to_string(password).unwrap();

    let done = super::restoring::restore(&world, &run.copy.unwrap(), "server", None).unwrap();
    let out = done
        .path
        .strip_prefix(&world.root)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    for secret in planted.iter().copied().chain([&*recovery, &*password]) {
        assert!(!world.holds(&out, secret), "{secret} is in the copy");
    }
    let written = fs::read(done.path.join("settings.json")).unwrap();
    let written: serde_json::Value = serde_json::from_slice(&written).unwrap();
    let members: BTreeSet<_> = written
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let expected = [
        "apps", "at", "folders", "name", "places", "timeZone", "version",
    ];
    assert_eq!(members, BTreeSet::from(expected));
    assert_eq!(written["folders"][0]["name"], "Photos");
    assert_eq!(fs::read_dir(&done.path).unwrap().count(), 1);
}
