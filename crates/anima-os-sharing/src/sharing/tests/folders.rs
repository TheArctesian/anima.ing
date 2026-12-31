//! The shares follow the folders.
use serde_json::json;

use super::{ANNA, House};
use crate::{people::Right, sharing::world::HOME};

fn follow(house: &mut House) {
    house.ask(&json!({"action": "follow"})).unwrap();
}

#[test]
fn a_removed_folder_closes_at_once_and_opens_when_it_is_put_back() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.folders(&[(house.films, "Films", true)]);
    follow(&mut house);
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    assert_eq!(house.right(ANNA, "Films"), None);
    house.folders(&[(house.films, "Films", false)]);
    follow(&mut house);
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

#[test]
fn an_erased_folder_is_gone_and_a_restored_one_belongs_to_nobody() {
    let (mut house, anna) = House::with_anna();
    // A folder from a restore point has a new identifier, whatever its name is.
    let restored = uuid::Uuid::now_v7();
    house.folders(&[(restored, "Films", false)]);
    follow(&mut house);
    assert_eq!(house.right(ANNA, "Films"), None);
    let list = house.ask(&json!({"action": "list"})).unwrap();
    assert_eq!(list["people"][0]["folders"], json!([]));
    house.set_folders(anna, &[(restored, "read")]).unwrap();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
}

#[test]
fn a_folder_with_another_name_has_another_share() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.folders(&[(house.films, "Cinema", false)]);
    follow(&mut house);
    assert!(!house.world.is_open(&connection));
    assert_eq!(house.right(ANNA, "Films"), None);
    assert_eq!(house.right(ANNA, "Cinema"), Some(Right::Write));
}

#[test]
fn a_folder_in_removed_cannot_be_given_but_a_person_can_keep_it() {
    let (mut house, anna) = House::with_anna();
    house.folders(&[(house.films, "Films", true), (house.photos, "Photos", true)]);
    let more = [(house.films, "write"), (house.photos, "read")];
    let refused = house.set_folders(anna, &more).unwrap_err();
    assert_eq!(refused.code(), "in_use");
    house.set_folders(anna, &more[..1]).unwrap();
}

#[test]
fn a_folder_record_that_cannot_be_read_closes_all() {
    let (mut house, anna) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    std::fs::write(house.path("folders.json"), "{").unwrap();
    let state = house.ask(&json!({"action": "follow"})).unwrap();
    assert_eq!(state, json!({"state": "failed"}));
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    // Access can still be taken away.
    house
        .ask(&json!({"action": "remove-person", "id": anna, "confirm": "Anna"}))
        .unwrap();
}

#[test]
fn two_folders_that_samba_takes_for_one_are_not_shared() {
    let (mut house, _) = House::with_anna();
    house.folders(&[
        (house.films, "filmſ", false),
        (house.photos, "Films", false),
    ]);
    follow(&mut house);
    assert!(!house.world.has_samba());
}
