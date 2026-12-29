//! What a program that lost its power leaves at a place: a lock, contents that no copy uses, a key.
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command},
    thread,
    time::Duration,
};

use anima_os_backup::{Reason, answer::Health, work::AdoptAsk};
use chrono::TimeDelta;
use uuid::Uuid;

use super::world::{BLUE, World};

/// The store of copies on a drive with one.
pub fn store(world: &World) -> PathBuf {
    let mut stores = fs::read_dir(world.drive(BLUE).join("anima-backup")).unwrap();
    stores.next().unwrap().unwrap().path()
}

/// restic as the server at this place starts it, but by hand.
pub fn restic(world: &World, place: Uuid) -> Command {
    let mut restic = Command::new(std::env::var_os("ANIMA_TEST_RESTIC").unwrap());
    let password = world.paths.state.join(format!("keys/{place}.password"));
    restic
        .env("RESTIC_REPOSITORY", store(world))
        .env("RESTIC_PASSWORD_FILE", password)
        .args(["--no-cache", "--quiet"]);
    restic
}

fn locks(world: &World) -> usize {
    let files = fs::read_dir(store(world).join("locks")).unwrap();
    // restic writes a lock under another name first.
    files
        .filter(|file| file.as_ref().unwrap().file_name().len() == 64)
        .count()
}

/// A check that holds the place for itself, for as long as it lives.
fn slow_check(world: &World, place: Uuid) -> Child {
    let child = restic(world, place)
        .args(["check", "--read-data", "--limit-download", "1"])
        .spawn()
        .unwrap();
    while locks(world) == 0 {
        thread::sleep(Duration::from_millis(5));
    }
    // A stopped program is still a live one, however long the test takes.
    let stop = Command::new("kill")
        .args(["-STOP", &child.id().to_string()])
        .status();
    assert!(stop.unwrap().success());
    child
}

#[test]
fn a_dead_program_does_not_stop_the_copies_but_a_live_one_does() {
    let Some(world) = World::new("lock left behind", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    world.run("server", place).unwrap();
    let mut check = slow_check(&world, place);
    world.later(TimeDelta::days(1));
    let run = world
        .with(|backup| backup.run_due())
        .unwrap()
        .runs
        .remove(0);
    assert_eq!(run.reason, Some(Reason::Busy));
    assert_eq!(world.state(), Health::Failed, "a copy is due");
    assert_eq!(locks(&world), 1, "the live program keeps its lock");
    assert!(world.with(|backup| backup.create_key(place)).is_err());

    check.kill().unwrap();
    check.wait().unwrap();
    assert_eq!(locks(&world), 1);
    world.later(TimeDelta::hours(1));
    let run = world
        .with(|backup| backup.run_due())
        .unwrap()
        .runs
        .remove(0);
    assert_eq!(run.reason, None);
    assert_eq!((world.state(), locks(&world)), (Health::Ok, 0));
}

#[test]
fn a_new_key_can_be_added_after_a_dead_program() {
    let Some(world) = World::new("lock and key", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    world.run("server", place).unwrap();
    let mut check = slow_check(&world, place);
    check.kill().unwrap();
    check.wait().unwrap();
    world.with(|backup| backup.create_key(place)).unwrap();
}

#[test]
fn a_take_over_goes_on_after_the_old_server_died_in_a_check() {
    let Some(old) = World::new("lock and take-over", "") else {
        return;
    };
    let (place, key) = old.ready_place();
    old.run("server", place).unwrap();
    let mut check = slow_check(&old, place);
    check.kill().unwrap();
    check.wait().unwrap();
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: None,
        recovery_key: key,
    };
    let new = World::new("replacement", "").unwrap();
    new.take_drive(&old);
    let id = new.with(|backup| backup.adopt(&ask)).unwrap().place.id;
    new.with(|backup| backup.take_over(id)).unwrap();
}

#[test]
fn a_failed_prune_is_tried_until_it_succeeds() {
    let broken = r#"case "$*" in *" prune"*) echo prune >> "$here/tried"; [ -e "$here/broken" ] && exit 1;; esac"#;
    let Some(world) = World::new("prune fails", broken) else {
        return;
    };
    let (place, _) = world.ready_place();
    for _ in 0..5 {
        world.run("server", place).unwrap();
    }
    let broken = world.root.join("bin/broken");
    fs::write(&broken, "").unwrap();
    world.later(TimeDelta::days(31));
    let clean = || world.with(|backup| backup.clean(place, None));
    for _ in 0..2 {
        assert!(clean().is_err());
        assert_eq!(world.copies().copies.len(), 3);
    }
    fs::remove_file(broken).unwrap();
    clean().unwrap();
    clean().unwrap();
    let tried = fs::read_to_string(world.root.join("bin/tried")).unwrap();
    assert_eq!(tried.lines().count(), 3, "and then no more");
}

#[test]
fn a_typed_key_does_not_stay_after_a_kill() {
    let Some(world) = World::new("typed key", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    let keys = world.paths.volatile.join("keys");
    let adopted = format!("{place}.password");
    for name in ["0199.typed", ".tmpAb12", &adopted] {
        fs::write(keys.join(name), "KEY").unwrap();
    }
    world.with(|backup| backup.recover()).unwrap();
    let left: Vec<_> = fs::read_dir(keys)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(left, [adopted]);
}
