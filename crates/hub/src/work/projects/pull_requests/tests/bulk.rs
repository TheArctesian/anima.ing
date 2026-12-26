//! A bulk merge's outcomes for each refusal and its deadline (PRJ-033).

use chrono::TimeDelta;

use super::{
    super::{
        bulk::{self, MergeOutcome},
        merge::Refusal,
    },
    rule::at,
};
use crate::api_errors::{ErrorCode, coded};

#[test]
fn prj_033_each_refusal_has_its_outcome_and_code() {
    for refusal in [
        Refusal::ForkInBulk,
        Refusal::ForkUnconfirmed,
        Refusal::ForkByAgent,
    ] {
        assert_eq!(refusal.outcome(), MergeOutcome::ForkRefused);
        assert_eq!(refusal.code().as_str(), "FORBIDDEN");
    }
    assert_eq!(Refusal::HeadMoved.outcome(), MergeOutcome::HeadMoved);
    assert_eq!(Refusal::NotReady.outcome(), MergeOutcome::NotReady);
    assert_eq!(Refusal::NoMethods.outcome(), MergeOutcome::MethodRefused);
    assert_eq!(Refusal::Blocked.outcome(), MergeOutcome::NotMergeable);
    assert_eq!(Refusal::Behind.code().as_str(), "CONFLICT");
    assert!(!bulk::is_internal(&async_graphql::Error::new("x")));
    assert!(!bulk::is_internal(&coded("x", ErrorCode::Conflict)));
    assert!(bulk::is_internal(&coded("x", ErrorCode::Internal)));
}

#[test]
fn prj_033_the_bulk_deadline_is_90_seconds_from_the_start() {
    let started = at();
    assert!(!bulk::past(started, started));
    assert!(!bulk::past(started, started + TimeDelta::seconds(89)));
    assert!(bulk::past(started, started + TimeDelta::seconds(90)));
}
