use super::*;
use crate::fleet::access::Scope;
use crate::fleet::device_leases::{Holder, HolderKind};

fn setup() -> (Caller, LeaseScope, Observation) {
    let now = Utc::now();
    let caller = Caller::authenticated(
        Holder {
            account: Uuid::from_u128(1).into(),
            token: Uuid::from_u128(2).into(),
            kind: HolderKind::Login,
            name: None,
        },
        Scope::Write,
        false,
    )
    .expect("fixture identity");
    let scope = LeaseScope {
        lease: Uuid::from_u128(3),
        generation: 1,
    };
    let observed = Observation {
        scope,
        id: Uuid::from_u128(4),
        display: Uuid::from_u128(5),
        observed_at: now,
        frame_at: now,
    };
    (caller, scope, observed)
}

#[test]
fn expired_rotated_or_wrong_generation_observations_cannot_accept_input() {
    let (caller, scope, observed) = setup();
    let current = CurrentObservation {
        current_display: observed.display,
        observation: observed,
    };
    let check = Check {
        caller: &caller,
        scope,
        request: Request {
            id: Uuid::from_u128(9),
            observation: observed.id,
            fingerprint: [42; 32],
        },
        current: Some(current),
        now: observed.observed_at + TimeDelta::seconds(2),
    };
    assert_eq!(check.current(), Ok(()));
    let too_old = Check {
        now: check.now + TimeDelta::milliseconds(1),
        ..check
    };
    assert_eq!(too_old.current(), Err(Error::Conflict));
    let new_display = Check {
        current: Some(CurrentObservation {
            current_display: Uuid::from_u128(6),
            ..current
        }),
        ..check
    };
    assert_eq!(new_display.current(), Err(Error::Conflict));
    let wrong_scope = Check {
        scope: LeaseScope {
            generation: 2,
            ..scope
        },
        ..check
    };
    assert_eq!(wrong_scope.current(), Err(Error::Conflict));
    let after = observed.observed_at + TimeDelta::seconds(30);
    let stale_observation = Check {
        current: Some(CurrentObservation {
            observation: Observation {
                frame_at: after,
                ..observed
            },
            ..current
        }),
        now: after,
        ..check
    };
    assert_eq!(stale_observation.current(), Err(Error::Conflict));
}
