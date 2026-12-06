use daemon_core::device_key::{Header, Proof, Request, Subject};
use daemon_core::wire::KeyKind;
use uuid::Uuid;

use super::{KeyStore, Slot, sign_request};
use crate::config::home::Home;

fn store() -> (tempfile::TempDir, KeyStore) {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().join("anima"));
    (dir, KeyStore::open(&home))
}

#[test]
fn w7_a_made_key_is_kept_and_reads_back_as_the_same_key() {
    let (_dir, store) = store();
    assert!(store.load(Slot::Current).unwrap().is_none());
    let made = store.make(Slot::Current).unwrap();
    let read = store.load(Slot::Current).unwrap().unwrap();
    assert_eq!(read.public(), made.public());
    if made.kind() == KeyKind::File {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let path = store.home.dir().join("device-key");
            let bits = std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(bits & 0o777, 0o600);
        }
    }
}

#[test]
fn w7_the_next_key_replaces_the_key_in_use_only_when_promoted() {
    let (_dir, store) = store();
    let current = store.make(Slot::Current).unwrap().public();
    let next = store.make(Slot::Next).unwrap().public();
    assert_ne!(current, next);
    assert_eq!(
        store.load(Slot::Current).unwrap().unwrap().public(),
        current
    );
    store.promote().unwrap();
    assert_eq!(store.load(Slot::Current).unwrap().unwrap().public(), next);
    assert!(store.load(Slot::Next).unwrap().is_none());
    store.promote().unwrap();
    assert_eq!(store.load(Slot::Current).unwrap().unwrap().public(), next);
    store.forget().unwrap();
    assert!(store.load(Slot::Current).unwrap().is_none());
}

#[test]
fn w7_a_signed_request_checks_with_the_public_part_and_the_seven_lines() {
    let (_dir, store) = store();
    let key = store.make(Slot::Current).unwrap();
    let (hub, device) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let time = "2026-12-05T10:00:10.75Z".parse().unwrap();
    let value = sign_request(
        &key,
        (hub, device),
        ("POST", "/work/v1/claim", Subject::Body(b"{}")),
        time,
    )
    .unwrap();
    let header = Header::parse(&value).unwrap();
    assert_eq!(header.key, key.public().id());
    assert_eq!(
        header.time,
        "2026-12-05T10:00:10Z"
            .parse::<chrono::DateTime<chrono::Utc>>()
            .unwrap()
    );
    let text = Request {
        hub,
        method: "POST",
        path: "/work/v1/claim",
        device,
        time: header.time,
        nonce: &header.nonce,
        subject: Subject::Body(b"{}"),
    }
    .text();
    assert!(key.public().verifies(&text, &header.signature));
    let again = sign_request(
        &key,
        (hub, device),
        ("POST", "/work/v1/claim", Subject::Body(b"{}")),
        time,
    )
    .unwrap();
    assert_ne!(Header::parse(&again).unwrap().nonce, header.nonce);
}

#[test]
fn w7_an_offer_proves_its_text() {
    let (_dir, store) = store();
    let key = store.make(Slot::Current).unwrap();
    let offer = key
        .offer(&Proof::Enrol {
            code: "anima_enrol_x",
        })
        .unwrap();
    assert!(offer.proves(&Proof::Enrol {
        code: "anima_enrol_x"
    }));
    assert_eq!(offer.public, key.public());
}

#[test]
fn w7_the_record_keeps_the_hub_and_the_state() {
    let (_dir, store) = store();
    assert_eq!(store.record().unwrap(), super::KeyRecord::default());
    let record = super::KeyRecord {
        hub: Some(Uuid::from_u128(1)),
        state: Some(daemon_core::wire::KeyState::Waiting),
    };
    store.save_record(record).unwrap();
    assert_eq!(store.record().unwrap(), record);
}

#[test]
fn w7_the_clock_follows_the_date_of_the_hub() {
    let clock = super::Clock::new();
    let received = "2026-12-05T10:00:00Z".parse().unwrap();
    clock.observe("Sat, 05 Dec 2026 10:05:00 GMT", received);
    let ahead = clock.now() - chrono::Utc::now();
    assert!((ahead.num_seconds() - 300).abs() <= 1, "{ahead}");
    clock.observe("Sat, 05 Dec 2026 10:00:01 GMT", received);
    assert!((clock.now() - chrono::Utc::now()).num_seconds().abs() <= 1);
    // A date more than an hour off is not taken.
    clock.observe("Sat, 05 Dec 2026 12:00:00 GMT", received);
    assert!((clock.now() - chrono::Utc::now()).num_seconds().abs() <= 1);
}
