//! Who can open what.
use serde_json::json;

use super::{ANNA, BEN, House};
use crate::{people::Right, sharing::world::HOME};

#[test]
fn a_person_opens_only_the_own_folders_with_the_own_password() {
    let (mut house, _) = House::with_anna();
    house.add(BEN, &[(house.films, "read"), (house.photos, "write")]);
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
    assert_eq!(house.right(("anna", ANNA.1), "films"), Some(Right::Write));
    assert_eq!(house.right(ANNA, "Photos"), None);
    assert_eq!(house.right(BEN, "Films"), Some(Right::Read));
    assert_eq!(house.right(BEN, "Photos"), Some(Right::Write));
    for who in [
        ("Anna", BEN.1),
        ("Anna", ""),
        ("", ""),
        ("guest", ""),
        ("anima-person-03", ANNA.1),
        ("anima-files", ANNA.1),
        ("root", ANNA.1),
    ] {
        assert_eq!(house.right(who, "Films"), None, "{who:?}");
    }
    assert_eq!(house.right(ANNA, "global"), None);
    assert_eq!(house.right(ANNA, "homes"), None);
}

#[test]
fn a_person_with_no_folder_has_no_password_in_samba() {
    let (mut house, _) = House::with_anna();
    house.add(BEN, &[]);
    let keys = std::fs::read_to_string(house.path("run/keys/smbpasswd")).unwrap();
    assert_eq!(keys.lines().count(), 1, "{keys}");
}

/// Each change that takes something away ends an open connection.
#[test]
fn what_is_taken_away_ends_at_once() {
    type Change = fn(&mut House, uuid::Uuid);
    let changes: [(Change, Option<Right>); 5] = [
        (
            |house, anna| drop(house.set_folders(anna, &[]).unwrap()),
            None,
        ),
        (
            |house, anna| drop(house.set_folders(anna, &[(house.films, "read")]).unwrap()),
            Some(Right::Read),
        ),
        (
            |house, anna| {
                let remove = json!({"action": "remove-person", "id": anna, "confirm": "Anna"});
                house.ask(&remove).unwrap();
            },
            None,
        ),
        (
            |house, anna| {
                let new =
                    json!({"action": "set-password", "id": anna, "password": "another password"});
                house.ask(&new).unwrap();
            },
            None,
        ),
        (
            |house, _| {
                house
                    .ask(&json!({"action": "set-network", "network": null}))
                    .unwrap();
            },
            None,
        ),
    ];
    for (number, (change, left)) in changes.into_iter().enumerate() {
        let (mut house, anna) = House::with_anna();
        house.add(BEN, &[(house.photos, "read")]);
        let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
        change(&mut house, anna);
        assert!(!house.world.is_open(&connection), "{number}");
        assert_eq!(house.right(ANNA, "Films"), left, "{number}");
    }
}

#[test]
fn what_is_added_ends_no_connection() {
    let (mut house, anna) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.add(BEN, &[(house.films, "read")]);
    house
        .set_folders(anna, &[(house.films, "write"), (house.photos, "read")])
        .unwrap();
    assert!(house.world.is_open(&connection));
    assert_eq!(house.right(BEN, "Films"), Some(Right::Read));
    assert_eq!(house.right(ANNA, "Photos"), Some(Right::Read));
}

#[test]
fn a_new_password_opens_and_the_old_one_does_not() {
    let (mut house, anna) = House::with_anna();
    let new = "another password";
    house
        .ask(&json!({"action": "set-password", "id": anna, "password": new}))
        .unwrap();
    assert_eq!(house.right(ANNA, "Films"), None);
    assert_eq!(house.right(("Anna", new), "Films"), Some(Right::Write));
}

#[test]
fn a_person_is_removed_only_with_the_typed_name() {
    let (mut house, anna) = House::with_anna();
    let remove = json!({"action": "remove-person", "id": anna, "confirm": "anna"});
    assert_eq!(house.code(&remove), "not_confirmed");
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

/// The new person has the account of the old one, and none of the access.
#[test]
fn a_new_person_in_the_same_account_gets_nothing_of_the_old_one() {
    let (mut house, anna) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house
        .ask(&json!({"action": "remove-person", "id": anna, "confirm": "Anna"}))
        .unwrap();
    let ben = house.add(BEN, &[(house.photos, "read")]);
    assert_eq!(house.sharing.record.person(ben).unwrap().slot, 1);
    assert_eq!(house.right(BEN, "Films"), None);
    assert_eq!(house.right(ANNA, "Films"), None);
    assert_eq!(house.right(("anima-person-01", ANNA.1), "Films"), None);
    assert!(!house.world.is_open(&connection));
}
