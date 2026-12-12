use std::cell::Cell;

use super::*;

fn reserved() -> (Follows, Owner, Uuid, Now) {
    let follows = Follows::default();
    let id = Uuid::new_v4();
    let device = Uuid::new_v4().into();
    let owner = Owner {
        operator: Uuid::new_v4().into(),
        token: Uuid::new_v4().into(),
        parent: None,
    };
    let now = Now(Utc::now(), Instant::now());
    assert!(follows.reserve(
        (
            owner,
            Receipt {
                id,
                device,
                container: "a".repeat(64),
                expires: now.0 + ABSOLUTE,
            }
        ),
        Enrollment::verified([5; 32]),
        now,
    ));
    (follows, owner, id, now)
}

fn later(now: Now, secs: u64) -> Now {
    Now(
        now.0 + TimeDelta::seconds(i64::try_from(secs).unwrap()),
        now.1 + std::time::Duration::from_secs(secs),
    )
}

#[test]
fn h92_refused_page_does_not_refresh_the_reader() {
    let (follows, owner, id, now) = reserved();
    let calls = Cell::new(0);
    let deadline = later(now, 6).0;
    let read = follows.read(
        (id, owner),
        None,
        (deadline, || {
            let next = calls.get() + 1;
            calls.set(next);
            later(now, next * 5)
        }),
    );
    assert!(matches!(read, Some(Read::Invalid)));
    let active = follows.active.lock().unwrap();
    assert_eq!(active[&id].reader_until, later(now, 20).0);
    assert_eq!(active[&id].reader_until_mono, later(now, 20).1);
}

#[test]
fn h92_read_and_status_observe_expiry_before_the_sweeper() {
    let (follows, owner, id, now) = reserved();
    let elapsed = || later(now, 21);
    assert!(matches!(
        follows.live(id, elapsed),
        Some(Read::Ended(End::Expired))
    ));
    let read = follows.read((id, owner), None, (later(now, 60).0, elapsed));
    assert!(matches!(read, Some(Read::Ended(End::Expired))));
    assert!(!follows.active.lock().unwrap().contains_key(&id));
}

#[test]
fn h92_expired_holder_cannot_append_or_renew_the_ring() {
    let (follows, owner, id, now) = reserved();
    let device = follows.active.lock().unwrap()[&id].receipt.device;
    let holder = Holder {
        device,
        attempt: 1,
        enrollment: Enrollment::verified([5; 32]),
        signer: KeyId::parse(&"A".repeat(43)).unwrap(),
    };
    assert!(follows.claim(id, holder.clone(), now));
    let chunk = Chunk {
        first_sequence: 1,
        entries: Some(vec![daemon_core::wire::container_follow::Line {
            text: "synthetic".to_owned(),
            cut: false,
        }]),
        source_gap: None,
    };
    assert!(matches!(
        follows.ingest(
            (id, &holder),
            (chunk, [0; 32]),
            (later(now, 5).0, || later(now, 6))
        ),
        Err(End::Expired)
    ));
    assert!(
        follows
            .read((id, owner), None, (later(now, 20).0, || later(now, 6)))
            .is_none()
    );
    assert!(matches!(follows.ended(id), Some(End::Expired)));
}
