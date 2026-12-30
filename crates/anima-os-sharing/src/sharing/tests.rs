mod access;
mod folders;
mod hostile;
mod left;
mod network;
mod restoring;
mod stops;

use std::{fs, path::Path};

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Paths, Sharing, State,
    world::{Caller, HOME, World},
};
use crate::{Error, Result, people::Right, request};

pub const ANNA: (&str, &str) = ("Anna", "correct horse");
pub const BEN: (&str, &str) = ("Ben", "battery staple");
pub const ROUTER: &str = "aa:aa:aa:aa:aa:01";

/// A server with the folders Films and Photos.
pub struct House {
    pub world: World,
    pub sharing: Sharing<World>,
    pub films: Uuid,
    pub photos: Uuid,
    place: tempfile::TempDir,
}

impl House {
    pub fn new() -> Self {
        let place = tempfile::tempdir().unwrap();
        for name in ["samba", "keys"] {
            fs::create_dir_all(place.path().join("run").join(name)).unwrap();
        }
        let world = World::new(place.path().join("run"));
        let (films, photos) = (Uuid::now_v7(), Uuid::now_v7());
        write_folders(
            place.path(),
            &[(films, "Films", false), (photos, "Photos", false)],
        );
        let sharing = Sharing::open(paths(place.path()), world.clone()).unwrap();
        let mut house = Self {
            world,
            sharing,
            films,
            photos,
            place,
        };
        house.sharing.follow().unwrap();
        house
    }

    /// At home, with Anna who may change Films.
    pub fn with_anna() -> (Self, Uuid) {
        let mut house = Self::new();
        house.choose_network();
        let anna = house.add(ANNA, &[(house.films, "write")]);
        assert_eq!(house.sharing.state, State::On);
        (house, anna)
    }

    pub fn choose_network(&mut self) {
        self.ask(
            &json!({"action": "set-network", "network": {"interface": "eth0", "router": ROUTER}}),
        )
        .unwrap();
    }

    pub fn ask(&mut self, request: &Value) -> Result<Value> {
        let request = request::parse(&serde_json::to_vec(request).unwrap())?;
        self.sharing.act(request)
    }

    pub fn code(&mut self, request: &Value) -> &'static str {
        self.ask(request).unwrap_err().code()
    }

    pub fn add(&mut self, who: (&str, &str), folders: &[(Uuid, &str)]) -> Uuid {
        let request = add_request(who, folders);
        let answer = self.ask(&request).unwrap();
        serde_json::from_value(answer["id"].clone()).unwrap()
    }

    pub fn set_folders(&mut self, id: Uuid, folders: &[(Uuid, &str)]) -> Result<Value> {
        self.ask(&json!({"action": "set-folders", "id": id, "folders": grants(folders)}))
    }

    /// What a computer at home can do with a share.
    pub fn right(&self, who: (&str, &str), share: &str) -> Option<Right> {
        self.right_from(HOME, who, share)
    }

    pub fn right_from(&self, from: Caller, who: (&str, &str), share: &str) -> Option<Right> {
        self.world.open(from, who, share).map(|(right, _)| right)
    }

    pub fn folders(&self, folders: &[(Uuid, &str, bool)]) {
        write_folders(self.place.path(), folders);
    }

    pub fn path(&self, name: &str) -> std::path::PathBuf {
        self.place.path().join(name)
    }

    /// The program starts again and reads all from the drive.
    pub fn start_again(&mut self) -> Result<()> {
        self.sharing = Sharing::open(paths(self.place.path()), self.world.clone())?;
        self.sharing.follow().map(drop)
    }
}

pub fn add_request((name, password): (&str, &str), folders: &[(Uuid, &str)]) -> Value {
    json!({"action": "add-person", "name": name, "password": password, "folders": grants(folders)})
}

fn grants(folders: &[(Uuid, &str)]) -> Vec<Value> {
    let folders = folders.iter();
    folders
        .map(|(id, right)| json!({"id": id, "right": right}))
        .collect()
}

fn paths(place: &Path) -> Paths {
    Paths {
        record: place.join("people.json"),
        folders: (place.join("folders.json"), "/persist/folders".into()),
        run: place.join("run"),
    }
}

fn write_folders(place: &Path, folders: &[(Uuid, &str, bool)]) {
    let folders: Vec<_> = (folders.iter())
        .map(|(id, name, removed)| {
            let removed = removed.then(|| json!({"at": null, "lastDay": null, "days": 0}));
            json!({"id": id, "name": name, "limitBytes": 1, "createdAt": null, "removed": removed,
                "sharesBytes": false, "access": [], "points": []})
        })
        .collect();
    let record = json!({"schema": 1, "folders": folders, "people": []});
    fs::write(place.join("folders.json"), record.to_string()).unwrap();
}

#[test]
fn nothing_is_open_before_the_first_share_and_after_the_last() {
    let mut house = House::new();
    let closed = |house: &House| {
        assert!(!house.world.has_samba());
        let rules = house.world.rules.borrow().clone().unwrap();
        assert!(!rules.contains(" accept\n"), "{rules}");
    };
    closed(&house);
    house.choose_network();
    let anna = house.add(ANNA, &[]);
    assert_eq!(house.sharing.state, State::Off);
    closed(&house);
    house.set_folders(anna, &[(house.films, "read")]).unwrap();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
    house.set_folders(anna, &[]).unwrap();
    assert_eq!(house.sharing.state, State::Off);
    closed(&house);
}

#[test]
fn a_person_is_added_with_all_folders_or_not_at_all() {
    let mut house = House::new();
    house.choose_network();
    let lost = Uuid::now_v7();
    let (films, photos) = (house.films, house.photos);
    let before = house.sharing.record.clone();
    for (request, code) in [
        (
            add_request(ANNA, &[(films, "read"), (lost, "read")]),
            "not_found",
        ),
        (
            add_request(ANNA, &[(films, "read"), (films, "write")]),
            "bad_request",
        ),
        (add_request(ANNA, &[(films, "own")]), "bad_request"),
        (
            add_request(("Anna", "short"), &[(films, "read")]),
            "bad_password",
        ),
        (
            add_request(("Anna", "Anna-password-2026"), &[(films, "read")]),
            "weak_password",
        ),
        (add_request(("a/b", ANNA.1), &[(films, "read")]), "bad_name"),
    ] {
        assert_eq!(house.code(&request), code);
        assert!(house.sharing.record == before && !house.world.has_samba());
    }
    house.add(ANNA, &[(films, "read"), (photos, "write")]);
    assert_eq!(house.code(&add_request(("ANNA", BEN.1), &[])), "name_taken");
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
    assert_eq!(house.right(ANNA, "Photos"), Some(Right::Write));
}

#[test]
fn a_second_try_changes_nothing_more() {
    let (mut house, anna) = House::with_anna();
    let (ben, change) = (Uuid::now_v7(), Uuid::now_v7());
    let mut add = add_request(BEN, &[(house.films, "read")]);
    add["requestId"] = json!(ben);
    let first = house.ask(&add).unwrap();
    assert_eq!(house.ask(&add).unwrap(), first);
    assert_eq!(house.sharing.record.people.len(), 2);

    let id = first["id"].clone();
    let remove =
        json!({"action": "remove-person", "id": id, "confirm": "Ben", "requestId": change});
    house.ask(&remove).unwrap();
    house.ask(&remove).unwrap();
    // The late second try of an add does not bring the person back.
    assert_eq!(house.ask(&add).unwrap()["id"], id);
    assert_eq!(house.right(BEN, "Films"), None);
    // The identifier of one change is not one for another.
    let other =
        json!({"action": "remove-person", "id": anna, "confirm": "Anna", "requestId": change});
    assert_eq!(house.code(&other), "bad_request");
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

#[test]
fn the_list_shows_people_and_folders_and_no_secret() {
    let (mut house, anna) = House::with_anna();
    house.folders(&[
        (house.films, "Films", false),
        (house.photos, "Homes", false),
    ]);
    let list = house.ask(&json!({"action": "list"})).unwrap();
    let home = json!({"interface": "eth0", "router": ROUTER});
    assert_eq!(
        list,
        json!({
            "state": "on",
            "network": home,
            "networks": [{"interface": "eth0", "kind": "cable", "address": "192.168.1.10",
                "routerAddress": "192.168.1.1", "router": ROUTER, "home": true}],
            "people": [{"id": anna, "name": "Anna",
                "folders": [{"id": house.films, "right": "write"}]}],
            "folders": [
                {"id": house.films, "name": "Films", "state": "ready", "people": 1},
                {"id": house.photos, "name": "Homes", "state": "bad_name", "people": 0},
            ],
        })
    );
}

#[test]
fn a_suggested_password_is_new_and_good() {
    let mut house = House::new();
    house.choose_network();
    let ask = json!({"action": "suggest-password"});
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        let answer = house.ask(&ask).unwrap();
        let password = answer["password"].as_str().unwrap().to_owned();
        let groups: Vec<_> = password.split('-').collect();
        assert!(groups.len() == 4 && groups.iter().all(|group| group.len() == 4));
        assert!(!password.contains(['i', 'l', 'o', '0', '1']), "{password}");
        seen.insert(password);
    }
    assert_eq!(seen.len(), 200);
    // Each sign comes: 3200 of them, and 31 are possible.
    let signs: std::collections::HashSet<_> = seen.iter().flat_map(|one| one.chars()).collect();
    assert_eq!(signs.len(), 32);
    let password = seen.iter().next().unwrap();
    house.add(("Anna", password), &[(house.films, "read")]);
    assert_eq!(house.right(("Anna", password), "Films"), Some(Right::Read));
}

#[test]
fn a_request_that_is_not_known_says_nothing_of_itself() {
    for text in [
        r#"{"action":"add-person","name":"Anna","password":"correct horse","folders":"correct horse"}"#,
        r#"{"action":"list","password":"correct horse"}"#,
        r#"{"action":"correct horse"}"#,
        "correct horse",
    ] {
        let error = request::parse(text.as_bytes()).unwrap_err();
        assert!(matches!(error, Error::BadRequest(_)));
        assert!(!format!("{error} {error:?}").contains("horse"));
    }
    let secret = r#"{"action":"set-password","id":"0197a3b0-0000-7000-8000-000000000000","password":"correct horse"}"#;
    let request = request::parse(secret.as_bytes()).unwrap();
    assert!(!format!("{request:?}").contains("horse"));
}
