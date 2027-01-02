//! A stop or a failure at each step.
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::{Value, json};

use super::{ANNA, BEN, House, State, add_request};
use crate::{people::Right, sharing::world::HOME};

const ALL: [((&str, &str), &str); 6] = [
    (ANNA, "Films"),
    (ANNA, "Photos"),
    (("Anna", "another password"), "Films"),
    (("Anna", "another password"), "Photos"),
    (BEN, "Films"),
    (BEN, "Photos"),
];

type Rights = Vec<Option<Right>>;

fn rights(house: &House) -> Rights {
    ALL.iter()
        .map(|(who, share)| house.right(*who, share))
        .collect()
}

fn requests(house: &House, anna: uuid::Uuid) -> Vec<Value> {
    let folders = |list: Value| json!({"action": "set-folders", "id": anna, "folders": list});
    vec![
        add_request(BEN, &[(house.films, "read"), (house.photos, "write")]),
        json!({"action": "set-password", "id": anna, "password": "another password"}),
        folders(json!([{"id": house.photos, "right": "read"}])),
        folders(json!([])),
        json!({"action": "remove-person", "id": anna, "confirm": "Anna"}),
        json!({"action": "set-network", "network": null}),
    ]
}

/// After a stop at each step of each change, the server has the old or the new access and nothing
/// between, also in the moment before the program runs again.
#[test]
fn a_stop_at_any_step_ends_in_the_old_or_the_new_access() {
    for number in 0..6 {
        let after = {
            let (mut house, anna) = House::with_anna();
            let request = requests(&house, anna).swap_remove(number);
            house.ask(&request).unwrap();
            rights(&house)
        };
        let mut stops = 0;
        for steps in 0.. {
            let (mut house, anna) = House::with_anna();
            let before = rights(&house);
            let request = requests(&house, anna).swap_remove(number);
            house.world.steps.set(Some(steps));
            let ended = catch_unwind(AssertUnwindSafe(|| drop(house.ask(&request))));
            house.world.steps.set(None);
            if ended.is_ok() {
                break;
            }
            stops += 1;
            for (at, now) in rights(&house).into_iter().enumerate() {
                assert!(
                    now <= before[at].max(after[at]),
                    "{number} {steps} {:?}",
                    ALL[at]
                );
            }
            if steps % 2 == 0 {
                house.world.end_samba();
            }
            house.start_again().unwrap();
            let found = rights(&house);
            assert!(
                found == before || found == after,
                "{number} {steps} {found:?}"
            );
        }
        assert!(stops > 1, "{number}");
    }
}

/// Each program can fail. The answer of a change that takes access away is good only when the
/// access is gone.
#[test]
fn a_failure_never_leaves_access_behind_a_good_answer() {
    for broken in [
        &["nft"][..],
        &["stop"],
        &["start"],
        &["ip"],
        &["arping"],
        &["nft", "stop"],
    ] {
        let (mut house, anna) = House::with_anna();
        let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
        house.world.broken.borrow_mut().extend(broken);
        let remove = json!({"action": "remove-person", "id": anna, "confirm": "Anna"});
        let answer = house.ask(&remove);
        let open = house.world.is_open(&connection);
        assert_eq!(open, broken.len() == 2, "{broken:?}");
        assert_eq!(answer.is_err(), open, "{broken:?}");
        if let Err(error) = answer {
            assert_eq!(error.code(), "still_open");
            // The account of the person is not free before the access is gone.
            let add = add_request(BEN, &[(house.photos, "read")]);
            assert_eq!(house.code(&add), "still_open");
            assert_eq!(house.sharing.record.people.len(), 0);
        }
        assert_eq!(house.sharing.state == State::StillOpen, open, "{broken:?}");
        house.world.broken.borrow_mut().clear();
        house.sharing.follow().unwrap();
        assert_eq!(house.sharing.state, State::Off);
        assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    }
}

fn state(house: &mut House) -> Value {
    house.ask(&json!({"action": "list"})).unwrap()["state"].take()
}

/// It stays the state of the list until a later look closes all, also when only the gate works.
#[test]
fn what_is_still_open_is_told_until_it_is_closed() {
    let (mut house, anna) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    let broken = ["nft", "stop", "start"];
    house.world.broken.borrow_mut().extend(broken);
    let folders = json!({"action": "set-folders", "id": anna, "folders": []});
    assert_eq!(house.code(&folders), "still_open");
    for _ in 0..2 {
        assert!(house.world.is_open(&connection));
        assert_eq!(state(&mut house), "still_open");
        assert_eq!(house.sharing.follow().unwrap_err().code(), "still_open");
    }
    house.world.broken.borrow_mut().remove("nft");
    assert_eq!(house.sharing.follow().unwrap(), State::Failed);
    assert!(!house.world.is_open(&connection));
    assert_eq!(state(&mut house), "failed");
}

#[test]
fn a_samba_that_does_not_start_is_told_and_tried_again() {
    let mut house = House::new();
    house.choose_network();
    house.world.broken.borrow_mut().insert("start");
    let answer = house
        .ask(&add_request(ANNA, &[(house.films, "read")]))
        .unwrap();
    assert_eq!(answer["state"], "failed");
    assert_eq!(house.right(ANNA, "Films"), None);
    house.world.broken.borrow_mut().clear();
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
    // It ended by itself.
    house.world.end_samba();
    house.sharing.follow().unwrap();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
}

#[test]
fn a_change_that_cannot_be_saved_is_not_done() {
    let (mut house, anna) = House::with_anna();
    // The place of the new record is taken by something that is not a file.
    std::fs::create_dir(house.path("people.pending")).unwrap();
    for request in requests(&house, anna) {
        assert_eq!(house.code(&request), "failed", "{request}");
        assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
        assert_eq!(house.right(BEN, "Films"), None);
    }
    // `still_open` is for a change that is saved, and this one is not.
    house.world.broken.borrow_mut().extend(["nft", "stop"]);
    let request = json!({"action": "set-password", "id": anna, "password": "another password"});
    assert_eq!(house.code(&request), "failed");
    assert_eq!(state(&mut house), "still_open");
}

#[test]
fn a_start_of_the_server_opens_the_same_shares() {
    let (mut house, _) = House::with_anna();
    house.world.end_samba();
    *house.world.rules.borrow_mut() = None;
    house.start_again().unwrap();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
    std::fs::write(house.path("people.json"), "{").unwrap();
    assert_eq!(house.start_again().unwrap_err().code(), "failed");
}
