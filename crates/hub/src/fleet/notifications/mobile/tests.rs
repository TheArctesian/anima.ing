use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{Binding, Change, Current, Enrollment, Environment, Slot};

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_900_000_000, 0).unwrap()
}

fn first() -> Enrollment {
    Enrollment {
        id: Uuid::from_u128(1).into(),
        binding: Binding {
            slot: Slot {
                owner: Uuid::from_u128(2).into(),
                phone: Uuid::from_u128(3).into(),
                environment: Environment::AppleProduction,
            },
            handle: Uuid::from_u128(4).into(),
            expires: now() + TimeDelta::hours(1),
        },
    }
}

fn current(entry: Enrollment) -> Current {
    Current {
        slot: entry.binding.slot,
        active: Some(entry),
    }
}

#[test]
fn a_retry_returns_the_same_id_but_cannot_extend_expiry() {
    let entry = first();
    let slot = current(entry);
    assert_eq!(
        slot.enroll(entry.binding, false, now()),
        Change::Existing(entry.id)
    );
    let extended = Binding {
        expires: entry.binding.expires + TimeDelta::days(1),
        ..entry.binding
    };
    assert_eq!(slot.enroll(extended, false, now()), Change::Reject);
    assert_eq!(
        slot.enroll(entry.binding, false, entry.binding.expires),
        Change::Reject
    );
}

#[test]
fn a_revoked_handle_cannot_be_enrolled_again_after_sign_out() {
    let entry = first();
    let empty = Current {
        slot: entry.binding.slot,
        active: None,
    };
    assert_eq!(
        empty.enroll(entry.binding, false, now()),
        Change::Install { revoke: None }
    );
    assert_eq!(empty.enroll(entry.binding, true, now()), Change::Reject);
    assert_eq!(empty.revoke(entry.id), None);
    assert_eq!(empty.destination(entry.id, true, now()), None);
}

#[test]
fn rotation_fences_a_delayed_provider_result_and_a_retry() {
    let old = first();
    let new = Enrollment {
        id: Uuid::from_u128(5).into(),
        binding: Binding {
            handle: Uuid::from_u128(6).into(),
            ..old.binding
        },
    };
    assert_eq!(
        current(old).enroll(new.binding, false, now()),
        Change::Install {
            revoke: Some(old.binding.handle)
        }
    );
    let slot = current(new);
    assert_eq!(slot.revoke(old.id), None);
    assert_eq!(slot.destination(old.id, true, now()), None);
    assert_eq!(slot.destination(new.id, false, now()), None);
    assert_eq!(slot.destination(new.id, true, new.binding.expires), None);
    assert_eq!(
        slot.destination(new.id, true, now()),
        Some(new.binding.handle)
    );
    assert_eq!(slot.revoke(new.id), Some(new.binding.handle));
}

#[test]
fn a_proof_for_another_phone_owner_or_environment_cannot_replace_an_install() {
    let entry = first();
    let original = entry.binding.slot;
    for slot in [
        Slot {
            phone: Uuid::from_u128(7).into(),
            ..original
        },
        Slot {
            owner: Uuid::from_u128(8).into(),
            ..original
        },
        Slot {
            environment: Environment::AppleSandbox,
            ..original
        },
    ] {
        let other = Binding {
            slot,
            handle: Uuid::from_u128(9).into(),
            ..entry.binding
        };
        assert_eq!(current(entry).enroll(other, false, now()), Change::Reject);
    }
}
