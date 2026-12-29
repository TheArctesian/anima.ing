use std::{collections::BTreeSet, fs, os::unix::fs::PermissionsExt as _, sync::atomic::Ordering};

use anima_os_backup::{
    Reason,
    answer::{CleanupState, Health, HeldBy, HowTested, TestState},
    work::Answered,
};
use chrono::TimeDelta;
use uuid::Uuid;

use super::world::{BLUE, GIB, World};
use crate::real::{random_file, tree};

fn cleanup(world: &World, place: Uuid, agree: bool) -> (CleanupState, u64) {
    let cleaned = world.with(|backup| {
        if agree {
            backup.agree(place, None)
        } else {
            backup.clean(place, None)
        }
    });
    match cleaned.unwrap() {
        Answered::Done(cleaned) => (cleaned.cleanup.state, cleaned.removed),
        Answered::Same(same) => panic!("{same:?}"),
    }
}

#[test]
fn old_copies_go_only_on_the_schedule() {
    let Some(world) = World::new("cleanup", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    for _ in 0..5 {
        world.run("server", place).unwrap();
    }
    // A full server or drive is no reason to delete a copy early.
    world.free.store(11 * GIB, Ordering::Relaxed);
    assert_eq!(cleanup(&world, place, false), (CleanupState::Scheduled, 0));
    assert_eq!(world.copies().copies.len(), 5);
    world.free.store(100 * GIB, Ordering::Relaxed);

    world.later(TimeDelta::days(29));
    assert_eq!(cleanup(&world, place, false).1, 0);
    world.later(TimeDelta::days(2));
    // Of one day the newest stays, and the last three that a person asked for.
    assert_eq!(cleanup(&world, place, false).1, 2);
    assert_eq!(world.copies().copies.len(), 3);
    assert_eq!(cleanup(&world, place, false).1, 0);
}

#[test]
fn a_large_change_holds_the_cleanup_until_a_person_agrees() {
    let Some(world) = World::new("held cleanup", "") else {
        return;
    };
    let photos = world.folder("Photos", &[]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    for name in ["a", "b", "c"] {
        random_file(&photos.path.join(name), 4);
    }
    for _ in 0..4 {
        world.run(&thing, place).unwrap();
    }
    assert_eq!(cleanup(&world, place, false).0, CleanupState::Scheduled);
    for name in ["a", "b"] {
        random_file(&photos.path.join(name), 4);
    }
    world.run(&thing, place).unwrap();
    world.later(TimeDelta::days(31));
    assert_eq!(cleanup(&world, place, false), (CleanupState::Held, 0));
    assert_eq!(world.copies().copies.len(), 5);
    assert_eq!(cleanup(&world, place, true), (CleanupState::Scheduled, 2));
}

#[test]
fn a_test_brings_files_back_and_removes_them() {
    let Some(world) = World::new("monthly test", "") else {
        return;
    };
    let photos = world.folder("Photos", &[]);
    random_file(&photos.path.join("a"), 2);
    let (place, _) = world.ready_place();
    let test = || world.with(|backup| backup.test(place, None));
    assert_eq!(
        test().unwrap_err().reason,
        Reason::CheckFailed,
        "there is no copy yet"
    );
    world.with(|backup| backup.run_due()).unwrap();
    let state = || {
        world.with(|backup| backup.status()).unwrap().places[0]
            .test
            .state
    };
    test().unwrap();
    assert_eq!(
        (state(), world.state()),
        (TestState::FilesChecked, Health::Ok)
    );
    let left = fs::read_dir(world.paths.state.join("restores"))
        .unwrap()
        .count();
    assert_eq!(left, 0);

    world.free.store(9 * GIB, Ordering::Relaxed);
    test().unwrap();
    assert_eq!(
        (state(), world.state()),
        (TestState::NoSpace, Health::NotTested)
    );
    world.free.store(100 * GIB, Ordering::Relaxed);

    let (largest, ..) = tree(&world.drive(BLUE))
        .into_iter()
        .filter(|(path, ..)| path.components().any(|part| part.as_os_str() == "data"))
        .max_by_key(|(_, _, _, contents)| contents.len())
        .unwrap();
    let largest = world.drive(BLUE).join(largest);
    let mut contents = fs::read(&largest).unwrap();
    let middle = contents.len() / 2;
    contents[middle] ^= 1;
    fs::set_permissions(&largest, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&largest, contents).unwrap();
    assert!(test().is_err());
    assert_eq!(
        (state(), world.state()),
        (TestState::Failed, Health::NotTested)
    );
}

#[test]
fn a_failed_test_holds_the_cleanup_until_one_passes_or_a_person_agrees() {
    let broken = r#"case "$*" in *" check "*) [ -e "$here/broken" ] && exit 1;; esac"#;
    let Some(world) = World::new("test holds cleanup", broken) else {
        return;
    };
    let (place, _) = world.ready_place();
    for _ in 0..5 {
        world.run("server", place).unwrap();
    }
    world.later(TimeDelta::days(31));
    let broken = world.root.join("bin/broken");
    let test = || world.with(|backup| backup.test(place, None));
    let reason = || {
        world.with(|backup| backup.status()).unwrap().places[0]
            .cleanup
            .reason
    };
    fs::write(&broken, "").unwrap();
    assert!(test().is_err());
    assert_eq!(cleanup(&world, place, false), (CleanupState::Held, 0));
    // Too little space to test proves nothing.
    world.free.store(9 * GIB, Ordering::Relaxed);
    test().unwrap();
    world.free.store(100 * GIB, Ordering::Relaxed);
    assert_eq!(reason(), Some(HeldBy::TestFailed));
    fs::remove_file(&broken).unwrap();
    test().unwrap();
    assert_eq!(reason(), None);
    fs::write(&broken, "").unwrap();
    assert!(test().is_err());
    assert_eq!(cleanup(&world, place, true), (CleanupState::Scheduled, 2));
}

/// Takes one file away after a restore that restic calls a success.
const LOSES: &str = r#"
case "$*" in
  *" restore "*) [ -e "$here/lose" ] && {
    "$restic" "$@" || exit
    for word; do [ "$last" = --target ] && target=$word; last=$word; done
    find "$target" -type f | head -1 | while read -r file; do rm "$file"; done
    exit 0
  };;
esac"#;

#[test]
fn a_test_compares_what_came_back() {
    let Some(world) = World::new("test compares", LOSES) else {
        return;
    };
    let photos = world.folder("Photos", &[("2026/a", "a"), ("2026/b", "b")]);
    std::os::unix::fs::symlink("2026", photos.path.join("link")).unwrap();
    let (place, _) = world.ready_place();
    world.with(|backup| backup.run_due()).unwrap();
    let test = || world.with(|backup| backup.test(place, None));
    test().unwrap();
    let tested = || {
        world.with(|backup| backup.status()).unwrap().places[0]
            .test
            .clone()
    };
    let good = tested();
    let photos = &good.things[0];
    assert_eq!((photos.files, photos.bytes), (3, 2));
    fs::write(world.root.join("bin/lose"), "").unwrap();
    assert_eq!(test().unwrap_err().reason, Reason::CheckFailed);
    assert_eq!(tested().state, TestState::Failed);
    assert_eq!(tested().things, good.things, "the last good results stay");
}

#[test]
fn a_large_thing_gives_another_sample_each_time_and_says_so() {
    let Some(world) = World::new("test sample", "") else {
        return;
    };
    let films = world.folder("Films", &[]);
    for name in 0..60 {
        fs::write(films.path.join(format!("film *{name}")), [b'x'; 1024]).unwrap();
    }
    let (place, _) = world.ready_place();
    world.with(|backup| backup.run_due()).unwrap();
    // Room for 20 KiB of the 60.
    world.free.store(10 * GIB + 22 * 1024, Ordering::Relaxed);
    let sample = || {
        let from = world.arguments().len();
        world.with(|backup| backup.test(place, None)).unwrap();
        let status = world.with(|backup| backup.status()).unwrap();
        assert_eq!(status.state, Health::Ok);
        let test = &status.places[0].test;
        assert_eq!(test.state, TestState::PartlyChecked);
        let results: Vec<_> = test
            .things
            .iter()
            .map(|thing| (thing.result, thing.files))
            .collect();
        assert_eq!(results, [(HowTested::Sample, 10), (HowTested::Whole, 1)]);
        let arguments = world.arguments().split_off(from);
        let asked = arguments.lines().filter(|word| word.starts_with("/film "));
        asked.map(str::to_owned).collect::<BTreeSet<_>>()
    };
    let first = sample();
    assert_eq!(first.len(), 10);
    assert_ne!(sample(), first);

    // One file that is larger than all the room cannot come back.
    fs::write(films.path.join("large"), vec![b'x'; 64 * 1024]).unwrap();
    for name in 0..60 {
        fs::remove_file(films.path.join(format!("film *{name}"))).unwrap();
    }
    world.free.store(100 * GIB, Ordering::Relaxed);
    world.run(&format!("folder:{}", films.id), place).unwrap();
    world.free.store(10 * GIB + 22 * 1024, Ordering::Relaxed);
    let state = |days| {
        world.later(TimeDelta::days(days));
        world.with(|backup| backup.test(place, None)).unwrap();
        world.with(|backup| backup.status()).unwrap().places[0]
            .test
            .things[0]
            .result
    };
    assert_eq!(state(30), HowTested::Sample, "of the last month");
    assert_eq!(state(30), HowTested::NotTested);
}
