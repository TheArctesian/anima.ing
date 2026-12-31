//! The people of an earlier server, from its backup.
use std::fs;

use serde_json::{Value, json};
use uuid::Uuid;

use super::{ANNA, BEN, House, State};
use crate::{people::Right, request};

/// The record of a server with Anna, who may change Films and open Photos, and Ben, who may open
/// Films.
fn earlier() -> (Value, House) {
    let mut old = House::new();
    old.choose_network();
    old.add(BEN, &[(old.films, "read")]);
    old.add(ANNA, &[(old.films, "write"), (old.photos, "read")]);
    let bytes = fs::read(old.path("people.json")).unwrap();
    (serde_json::from_slice(&bytes).unwrap(), old)
}

fn restore(record: &Value, folders: &[(Uuid, Uuid)]) -> Value {
    ask("restore-people", record, folders)
}

fn ask(action: &str, record: &Value, folders: &[(Uuid, Uuid)]) -> Value {
    let folders: Vec<_> = (folders.iter())
        .map(|(from, to)| json!({"from": from, "to": to}))
        .collect();
    json!({"action": action, "record": record.to_string(), "folders": folders})
}

type Change = fn(&mut Value);

fn stored(house: &House) -> Value {
    serde_json::from_slice(&fs::read(house.path("people.json")).unwrap()).unwrap()
}

#[test]
fn people_sign_in_with_the_same_passwords_after_the_network_is_chosen() {
    let (record, old) = earlier();
    let mut new = House::new();
    let folders = [(old.films, new.films), (old.photos, new.photos)];
    let answer = new.ask(&restore(&record, &folders)).unwrap();
    assert_eq!(answer, json!({"id": null, "state": "no_network"}));
    assert!(!new.world.has_samba());
    assert_eq!(new.right(ANNA, "Films"), None);
    assert_eq!(
        stored(&new)["home"],
        Value::Null,
        "the old network came too"
    );
    new.start_again().unwrap();
    assert!(!new.world.has_samba());

    new.choose_network();
    assert_eq!(new.right(ANNA, "Films"), Some(Right::Write));
    assert_eq!(new.right(ANNA, "Photos"), Some(Right::Read));
    assert_eq!(new.right(BEN, "Films"), Some(Right::Read));
    assert_eq!(new.right(BEN, "Photos"), None);
    assert_eq!(new.right((ANNA.0, BEN.1), "Films"), None);
}

/// Films and Photos have the same names here, but they did not come from the old server.
#[test]
fn a_folder_that_did_not_come_back_gives_no_access() {
    let (record, old) = earlier();
    let mut new = House::new();
    new.choose_network();
    let answer = new
        .ask(&restore(&record, &[(old.photos, new.films)]))
        .unwrap();
    assert_eq!(answer["state"], "on");
    // The right belongs to the folder, not to its name.
    assert_eq!(new.right(ANNA, "Films"), Some(Right::Read));
    assert_eq!(new.right(ANNA, "Photos"), None);
    assert_eq!(new.right(BEN, "Films"), None);

    let mut none = House::new();
    none.choose_network();
    assert_eq!(none.ask(&restore(&record, &[])).unwrap()["state"], "off");
    assert_eq!(stored(&none)["people"].as_array().unwrap().len(), 2);
    let unknown = [(old.films, Uuid::now_v7())];
    let mut other = House::new();
    assert_eq!(other.code(&restore(&record, &unknown)), "not_found");
    let twice = [(old.films, other.films), (old.films, other.photos)];
    assert_eq!(other.code(&restore(&record, &twice)), "bad_request");
    let one = [(old.films, other.films), (old.photos, other.films)];
    assert_eq!(other.code(&restore(&record, &one)), "bad_request");
    assert!(!other.path("people.json").exists());
}

#[test]
fn a_server_with_people_keeps_them() {
    let (record, old) = earlier();
    let (mut new, anna) = House::with_anna();
    let before = stored(&new);
    let asked = restore(&record, &[(old.films, new.films)]);
    assert_eq!(new.code(&asked), "has_people");
    assert_eq!(stored(&new), before);
    new.ask(&json!({"action": "remove-person", "id": anna, "confirm": "Anna"}))
        .unwrap();
    new.ask(&asked).unwrap();
    assert_eq!(new.right(BEN, "Films"), Some(Right::Read));
}

#[test]
fn a_second_try_after_a_lost_answer_is_good() {
    let (record, old) = earlier();
    let mut new = House::new();
    let mut asked = restore(&record, &[(old.films, new.films)]);
    asked["requestId"] = json!(Uuid::now_v7());
    let first = new.ask(&asked).unwrap();
    new.start_again().unwrap();
    assert_eq!(new.ask(&asked).unwrap(), first);
    assert_eq!(stored(&new)["people"].as_array().unwrap().len(), 2);
}

#[test]
fn a_record_that_is_not_sound_is_refused_whole() {
    let (record, old) = earlier();
    let changes: [(&str, Change); 14] = [
        ("newer", |all| all["schema"] = json!(2)),
        ("unknown field", |all| all["guests"] = json!(true)),
        ("unknown field of a person", |all| {
            all["people"][1]["admin"] = json!(true);
        }),
        ("no people", |all| {
            all.as_object_mut().unwrap().remove("people");
        }),
        ("not a record", |all| *all = json!([])),
        ("nothing", |all| *all = Value::Null),
        ("short key", |all| all["people"][1]["key"] = json!("00")),
        ("key with a line", |all| {
            all["people"][1]["key"] = json!(format!("{}\n", "0".repeat(31)));
        }),
        ("name with a line", |all| {
            all["people"][1]["name"] = json!("Anna\n[all]");
        }),
        ("name of an account", |all| {
            all["people"][1]["name"] = json!("root");
        }),
        ("one name twice", |all| {
            all["people"][1]["name"] = json!("BEN");
        }),
        ("one account twice", |all| {
            all["people"][1]["slot"] = json!(1);
        }),
        ("unknown right", |all| {
            all["people"][1]["folders"][0]["right"] = json!("own");
        }),
        ("one folder twice", |all| {
            let first = all["people"][1]["folders"][0].clone();
            all["people"][1]["folders"][1] = first;
        }),
    ];
    let mut new = House::new();
    new.choose_network();
    let before = stored(&new);
    let folders = [(old.films, new.films)];
    for (what, change) in changes {
        let mut wrong = record.clone();
        change(&mut wrong);
        for action in ["preview-people", "restore-people"] {
            let code = new.code(&ask(action, &wrong, &folders));
            assert_eq!(code, "bad_copy", "{what}");
        }
        assert_eq!(stored(&new), before, "{what}");
        assert!(!new.world.has_samba());
    }
    // Of two values for one name, a reader could take another one than we do.
    let text = record.to_string();
    let twice = text.replacen("\"home\":", "\"home\":null,\"home\":", 1);
    for wrong in ["", "{", &twice, &format!("{text}{text}")] {
        let mut asked = restore(&record, &folders);
        asked["record"] = json!(wrong);
        assert_eq!(new.code(&asked), "bad_copy", "{wrong}");
    }
    new.ask(&restore(&record, &folders)).unwrap();
}

#[test]
fn the_preview_names_people_and_folders_and_no_key() {
    let (record, old) = earlier();
    let (mut new, _) = House::with_anna();
    let before = stored(&new);
    let asked = ask("preview-people", &record, &[(old.films, new.photos)]);
    let answer = new.ask(&asked).unwrap();
    assert_eq!(
        answer,
        json!({"present": 1, "people": [
            {"name": "Ben", "folders": [{"from": old.films, "right": "read", "to": new.photos}]},
            {"name": "Anna", "folders": [
                {"from": old.films, "right": "write", "to": new.photos},
                {"from": old.photos, "right": "read", "to": null},
            ]},
        ]})
    );
    assert_eq!(stored(&new), before);
    let request = request::parse(&serde_json::to_vec(&asked).unwrap()).unwrap();
    let key = record["people"][0]["key"].as_str().unwrap();
    assert!(!format!("{request:?}").contains(key));
}

#[test]
fn a_stop_in_the_middle_ends_with_all_or_nobody() {
    let (record, old) = earlier();
    for steps in 0.. {
        let mut new = House::new();
        new.choose_network();
        let asked = restore(&record, &[(old.films, new.films)]);
        new.world.steps.set(Some(steps));
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| new.ask(&asked)));
        new.world.steps.set(None);
        new.world.end_samba();
        new.start_again().unwrap();
        let people = stored(&new)["people"].as_array().unwrap().len();
        assert!(people == 0 || people == 2, "{steps}: {people}");
        let wanted = (people == 2).then_some(Right::Write);
        assert_eq!(new.right(ANNA, "Films"), wanted);
        if ended.is_ok() {
            assert_eq!(new.sharing.follow().unwrap(), State::On);
            return;
        }
    }
}

/// The first person who comes gets the account of the one who was removed here.
#[test]
fn nobody_comes_before_the_access_of_a_removed_person_ended() {
    let (record, old) = earlier();
    let (mut new, anna) = House::with_anna();
    new.world.broken.borrow_mut().extend(["nft", "stop"]);
    let remove = json!({"action": "remove-person", "id": anna, "confirm": "Anna"});
    assert_eq!(new.code(&remove), "still_open");
    let asked = restore(&record, &[(old.films, new.films)]);
    assert_eq!(new.code(&asked), "still_open");
    assert_eq!(stored(&new)["people"], json!([]));
    new.world.broken.borrow_mut().clear();
    new.ask(&asked).unwrap();
    assert_eq!(new.right(BEN, "Films"), Some(Right::Read));
}
