use std::fs;

use anima_os_backup::{
    Reason,
    answer::{Health, KeyState, PlaceState, Problem},
    work::Host as _,
};

use super::world::{BLUE, World};

/// Writes down which key files are on the drive of the server while restic works.
const LIST_KEYS: &str = r#"ls "$here/../persist/backup/keys" >> "$here/seen""#;

#[test]
fn copies_stay_off_until_the_recovery_key_is_typed_back() {
    let Some(world) = World::new("recovery key", LIST_KEYS) else {
        return;
    };
    assert_eq!(world.state(), Health::NotSetUp);
    let place = world
        .with(|backup| backup.add_place(BLUE, "Blue drive"))
        .unwrap()
        .place;
    assert_eq!(place.state, PlaceState::NeedsKey);
    assert_eq!(
        world.run("server", place.id).unwrap_err().reason,
        Reason::NeedsPerson
    );
    assert_eq!(world.with(|backup| backup.run_due()).unwrap().runs, []);

    let made = world.with(|backup| backup.create_key(place.id)).unwrap();
    assert!(made.warning.contains("both this server and this key"));
    let state = || {
        world.with(|backup| backup.status()).unwrap().places[0]
            .recovery_key
            .state
    };
    assert_eq!(state(), KeyState::NotChecked);
    assert_eq!(
        world.run("server", place.id).unwrap_err().reason,
        Reason::NeedsPerson
    );

    let wrong = ["0000"; 8].join("-");
    let refused = world.with(|backup| backup.check_key(place.id, &wrong));
    assert_eq!(refused.unwrap_err().reason, Reason::KeyRefused);
    assert_eq!(state(), KeyState::NotChecked);

    let typed = made.recovery_key.to_lowercase().replace('-', " ");
    world
        .with(|backup| backup.check_key(place.id, &typed))
        .unwrap();
    assert_eq!(state(), KeyState::Checked);
    world.run("server", place.id).unwrap();

    let seen = fs::read_to_string(world.root.join("bin/seen")).unwrap();
    assert!(
        seen.contains(".password") && !seen.contains(".typed"),
        "{seen}"
    );
    for folder in ["persist", "run", "drives", "bin"] {
        assert!(
            !world.holds(folder, &made.recovery_key),
            "the key is in {folder}"
        );
    }
}

#[test]
fn the_password_of_the_server_does_not_count_as_the_recovery_key() {
    let Some(world) = World::new("server password", "") else {
        return;
    };
    let place = world
        .with(|backup| backup.add_place(BLUE, "Blue drive"))
        .unwrap()
        .place;
    // A person could only do this on purpose, but the server would then hold their key.
    let password = world
        .paths
        .state
        .join(format!("keys/{}.password", place.id));
    let made = world
        .with(|backup| backup.create_key(place.id))
        .unwrap()
        .recovery_key;
    let own = fs::read_to_string(&password).unwrap();
    assert_ne!(own, made);
    assert!(own.len() >= 64);
    let refused = world.with(|backup| backup.check_key(place.id, &own));
    assert_eq!(refused.unwrap_err().reason, Reason::KeyRefused);
}

#[test]
fn a_new_recovery_key_ends_the_earlier_one_only_when_it_is_proven() {
    let Some(world) = World::new("new recovery key", "") else {
        return;
    };
    let (place, first) = world.ready_place();
    let second = world
        .with(|backup| backup.create_key(place))
        .unwrap()
        .recovery_key;
    let key = || world.with(|backup| backup.status()).unwrap().places[0].recovery_key;
    // The new key is not typed back, so the earlier one counts and copies go on.
    assert_eq!((key().state, key().pending), (KeyState::Checked, true));
    world.run("server", place).unwrap();
    // To type the earlier one proves nothing of the new one, and ends neither.
    let refused = world.with(|backup| backup.check_key(place, &first));
    assert_eq!(refused.unwrap_err().reason, Reason::KeyRefused);
    assert!(world.opens(&first) && world.opens(&second));
    // The person lost the paper with the new key, and makes another one.

    let third = world
        .with(|backup| backup.create_key(place))
        .unwrap()
        .recovery_key;
    world
        .with(|backup| backup.check_key(place, &third))
        .unwrap();
    assert!(world.opens(&third) && !world.opens(&first) && !world.opens(&second));
    assert_eq!((key().state, key().pending), (KeyState::Checked, false));
    world.run("server", place).unwrap();
    world
        .with(|backup| backup.check_key(place, &third))
        .unwrap();
}

#[test]
fn a_drive_that_must_not_be_used_is_refused_and_unchanged() {
    let Some(world) = World::new("refused drives", "") else {
        return;
    };
    let add = || world.with(|backup| backup.add_place(BLUE, "Blue drive"));
    let problem = || world.with(|backup| backup.places()).unwrap().candidates[0].problem;
    assert_eq!(problem(), None);

    world.change_drive(|drive| drive.in_use = true);
    assert_eq!(problem(), Some(Problem::InUse));
    assert_eq!(add().unwrap_err().reason, Reason::BadRequest);

    world.change_drive(|drive| {
        drive.in_use = false;
        drive.format = Some("ntfs".into());
    });
    assert_eq!(problem(), Some(Problem::NotFormatted));
    assert_eq!(add().unwrap_err().reason, Reason::BadRequest);

    // The list of drives can be wrong, so the mount itself is looked at too.
    world.change_drive(|drive| drive.format = Some("ext4".into()));
    world.plug_the_system_disk();
    assert_eq!(add().unwrap_err().reason, Reason::BadRequest);
    assert_eq!(fs::read_dir(world.drive(BLUE)).unwrap().count(), 0);
    assert_eq!(world.arguments(), "", "restic never started");
    assert_eq!(world.with(|backup| backup.places()).unwrap().places, []);
}

#[test]
fn a_forgotten_place_can_be_chosen_again_without_its_key() {
    let Some(world) = World::new("forget", "") else {
        return;
    };
    let (place, key) = world.ready_place();
    world.run("server", place).unwrap();
    assert_eq!(
        world.with(|backup| backup.places()).unwrap().candidates[0].problem,
        Some(Problem::AlreadyAdded)
    );
    let before = crate::real::tree(&world.drive(BLUE));
    world.with(|backup| backup.forget_place(place)).unwrap();
    assert_eq!(crate::real::tree(&world.drive(BLUE)), before);
    let listed = world.with(|backup| backup.places()).unwrap();
    assert_eq!(listed.places, []);
    assert!(listed.candidates[0].holds_copies);
    assert_eq!(world.with(|backup| backup.run_due()).unwrap().runs, []);

    let again = world
        .with(|backup| backup.add_place(BLUE, "Green drive"))
        .unwrap()
        .place;
    assert_eq!((again.id, &*again.name), (place, "Green drive"));
    assert_eq!(again.state, PlaceState::Ready);
    assert_eq!(world.copies().copies.len(), 1);
    world.run("server", place).unwrap();
    assert_eq!(world.copies().copies.len(), 2);
    assert!(world.opens(&key), "the earlier recovery key too");

    // Without its own access the server says so, and makes no second store beside the copies.
    world.with(|backup| backup.forget_place(place)).unwrap();
    let password = world.paths.state.join(format!("keys/{place}.password"));
    fs::write(&password, "wrong").unwrap();
    let before = crate::real::tree(&world.drive(BLUE));
    let add = || world.with(|backup| backup.add_place(BLUE, "Blue drive"));
    assert_eq!(add().unwrap_err().reason, Reason::NeedsPerson);
    fs::remove_file(password).unwrap();
    assert_eq!(add().unwrap_err().reason, Reason::NeedsPerson);
    assert_eq!(crate::real::tree(&world.drive(BLUE)), before);

    // The copies are gone, so the drive starts anew.
    fs::remove_dir_all(world.drive(BLUE).join("anima-backup")).unwrap();
    assert_ne!(add().unwrap().place.id, place);
}

#[test]
fn a_status_touches_no_drive_and_needs_no_lock() {
    let Some(world) = World::new("status", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    world.run("server", place).unwrap();
    let lock = fs::File::open(world.paths.volatile.join("lock")).unwrap();
    lock.lock().unwrap();
    let (mounts, calls) = (
        world.mounts.load(std::sync::atomic::Ordering::Relaxed),
        world.arguments(),
    );
    let status = world.with(|backup| backup.status()).unwrap();
    assert_eq!(status.places[0].state, PlaceState::Ready);
    assert_eq!(
        mounts,
        world.mounts.load(std::sync::atomic::Ordering::Relaxed)
    );
    assert_eq!(calls, world.arguments());
    assert_eq!(world.run("server", place).unwrap_err().reason, Reason::Busy);
    drop(lock);
    assert!(world.present(BLUE));
}
