use std::fs;

use anima_os_backup::{
    Failure, Reason,
    answer::{Access, Adopted, Health, KeyState, PlaceState},
    work::AdoptAsk,
};

use super::{
    restoring::restore,
    world::{BLUE, World},
};
use crate::real::tree;

fn adopt(world: &World, key: &str) -> Result<Adopted, Failure> {
    let ask = AdoptAsk {
        file_system: BLUE.into(),
        name: Some("Old server".into()),
        recovery_key: key.into(),
    };
    world.with(|backup| backup.adopt(&ask))
}

fn stays_unchanged(new: &World, id: uuid::Uuid) {
    let refused = new.run("server", id).unwrap_err();
    assert_eq!(refused.reason, Reason::NeedsPerson);
    assert!(new.with(|backup| backup.create_key(id)).is_err());
    assert_eq!(new.with(|backup| backup.run_due()).unwrap().runs, []);
}

/// A new server that has only the drive of an earlier one.
fn replacement(old: &World) -> World {
    let new = World::new("replacement", "").unwrap();
    new.take_drive(old);
    new
}

#[test]
fn a_replacement_server_needs_only_the_drive_and_the_key() {
    let Some(old) = World::new("adopt", "") else {
        return;
    };
    let photos = old.folder("Photos", &[("2026/beach.jpg", "sand")]);
    let thing = format!("folder:{}", photos.id);
    let (place, key) = old.ready_place();
    old.run(&thing, place).unwrap();
    old.run("server", place).unwrap();
    let files = tree(&photos.path);
    let new = replacement(&old);
    drop(old);
    let drive = tree(&new.drive(BLUE));

    let wrong = ["0000"; 8].join("-");
    assert_eq!(adopt(&new, &wrong).unwrap_err().reason, Reason::KeyRefused);
    assert_eq!(new.with(|backup| backup.places()).unwrap().places, []);

    let adopted = adopt(&new, &key).unwrap();
    assert_eq!(adopted.server.unwrap().name, "attic");
    assert_eq!(adopted.place.access, Access::ReadOnly);
    let names: Vec<_> = adopted
        .things
        .iter()
        .map(|thing| thing.name.clone().unwrap())
        .collect();
    assert_eq!(names, ["Photos", "Server settings"]);
    assert!(!new.holds("persist", &key), "the recovery key is stored");

    let back = restore(&new, &adopted.things[0].copy, &thing, None).unwrap();
    assert_eq!(tree(&back.path), files);
    assert!(back.folder.unwrap().name.starts_with("Photos (restored"));
    let id = adopted.place.id;
    stays_unchanged(&new, id);
    assert_eq!(tree(&new.drive(BLUE)), drive, "the old copies changed");

    // The person confirms that the earlier server is off.
    let taken = new.with(|backup| backup.take_over(id)).unwrap().place;
    assert_eq!(
        (taken.access, taken.state),
        (Access::ReadWrite, PlaceState::Ready)
    );
    new.run("server", id).unwrap();
    assert_eq!(new.copies().copies.len(), 3);
    assert!(!new.holds("run", &key) && !new.holds("persist", &key));
}

#[test]
fn a_restart_asks_for_the_recovery_key_again() {
    let Some(old) = World::new("adopt again", "") else {
        return;
    };
    let (place, key) = old.ready_place();
    old.run("server", place).unwrap();
    let new = replacement(&old);
    let id = adopt(&new, &key).unwrap().place.id;
    fs::remove_dir_all(&new.paths.volatile).unwrap();
    let state = || new.with(|backup| backup.status()).unwrap().places[0].state;
    assert_eq!(state(), PlaceState::NeedsPerson);
    let refused = new.with(|backup| backup.take_over(id));
    assert_eq!(refused.unwrap_err().reason, Reason::NeedsPerson);
    assert_eq!(adopt(&new, &key).unwrap().place.id, id);
    assert_eq!(state(), PlaceState::Ready);
}

#[test]
fn a_key_that_another_server_changed_must_be_typed_back() {
    let Some(old) = World::new("changed keys", "") else {
        return;
    };
    let (place, first) = old.ready_place();
    old.run("server", place).unwrap();
    let choose = || {
        let again = old.with(|backup| backup.add_place(BLUE, "Blue drive"));
        again.unwrap().place
    };
    old.with(|backup| backup.forget_place(place)).unwrap();
    assert_eq!(choose().recovery_key.state, KeyState::Checked);

    old.with(|backup| backup.forget_place(place)).unwrap();
    let new = replacement(&old);
    let id = adopt(&new, &first).unwrap().place.id;
    new.with(|backup| backup.take_over(id)).unwrap();
    let made = new.with(|backup| backup.create_key(id)).unwrap();
    let second = made.recovery_key;
    new.with(|backup| backup.check_key(id, &second)).unwrap();
    old.take_drive(&new);
    let back = choose();
    assert_eq!(back.recovery_key.state, KeyState::NotChecked);
    assert_eq!(back.state, PlaceState::NeedsKey);
    assert!(old.run("server", place).is_err(), "copies are off");
    assert!(old.with(|backup| backup.check_key(place, &first)).is_err());
    old.with(|backup| backup.check_key(place, &second)).unwrap();
    old.run("server", place).unwrap();
}

#[test]
fn a_key_that_another_server_changed_is_no_longer_called_good() {
    let broken = r#"case "$*" in *"key list"*) [ -e "$here/no-keys" ] && exit 1;; esac"#;
    for tests in [false, true] {
        let Some(old) = World::new("changed keys in use", broken) else {
            return;
        };
        let (place, first) = old.ready_place();
        old.run("server", place).unwrap();
        old.with(|backup| backup.test(place, None)).unwrap();
        old.with(|backup| backup.create_key(place)).unwrap();
        let shown = || old.with(|backup| backup.status()).unwrap().places.remove(0);
        let before = shown();
        assert!(before.recovery_key.pending);
        assert_eq!(old.state(), Health::Ok);

        let new = replacement(&old);
        let id = adopt(&new, &first).unwrap().place.id;
        new.with(|backup| backup.take_over(id)).unwrap();
        let second = new.with(|backup| backup.create_key(id)).unwrap();
        let second = second.recovery_key;
        new.with(|backup| backup.check_key(id, &second)).unwrap();
        old.take_drive(&new);

        let work = || {
            if tests {
                old.with(|backup| backup.test(place, None)).unwrap();
            } else {
                old.run("server", place).unwrap();
            }
        };
        let unreadable = old.root.join("bin/no-keys");
        fs::write(&unreadable, "").unwrap();
        work();
        assert_eq!(
            shown().recovery_key,
            before.recovery_key,
            "nothing is known"
        );
        fs::remove_file(unreadable).unwrap();
        // The copies go on, and each one says the same.
        for _ in 0..2 {
            work();
            let key = shown().recovery_key;
            assert_eq!((key.state, key.checked_at), (KeyState::NotChecked, None));
            assert!(!key.pending, "that key is gone too");
            assert_eq!(shown().state, PlaceState::NeedsPerson);
            assert_eq!(old.state(), Health::NeedsPerson);
        }
        assert!(old.with(|backup| backup.check_key(place, &first)).is_err());
        old.with(|backup| backup.check_key(place, &second)).unwrap();
        work();
        assert_eq!(shown().recovery_key.state, KeyState::Checked);
        assert_eq!(old.state(), Health::Ok);
    }
}

#[test]
fn to_adopt_again_with_a_new_key_is_enough() {
    let Some(old) = World::new("adopt after a new key", "") else {
        return;
    };
    let (place, first) = old.ready_place();
    old.run("server", place).unwrap();
    let new = replacement(&old);
    let id = adopt(&new, &first).unwrap().place.id;
    new.with(|backup| backup.check_place(id)).unwrap();
    old.take_drive(&new);
    let second = old.with(|backup| backup.create_key(place)).unwrap();
    let second = second.recovery_key;
    old.with(|backup| backup.check_key(place, &second)).unwrap();
    new.take_drive(&old);
    let again = adopt(&new, &second).unwrap().place;
    assert_eq!((again.id, again.state), (id, PlaceState::Ready));
    assert_eq!(again.recovery_key.state, KeyState::Checked);
}
