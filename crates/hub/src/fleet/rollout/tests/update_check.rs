//! What a new try of a daemon reports to the update check of its machine (R-908 item 1).

use super::{NEW, version};
use crate::fleet::{
    checks::OwnReport,
    rollout::{Cause, Outcome, Try, push::reported},
};

fn tried(outcome: Outcome) -> Try {
    Try {
        version: version(NEW),
        outcome,
        tries: 1,
    }
}

#[test]
fn r_908_a_passed_update_reports_up_and_a_rollback_by_the_machine_reports_down() {
    assert_eq!(
        reported(None, Some(tried(Outcome::Installed))),
        Some(OwnReport::Up)
    );
    for cause in [Cause::NoCheck, Cause::StartFailed, Cause::Failed] {
        let report = reported(None, Some(tried(Outcome::RolledBack(cause))));
        assert!(matches!(report, Some(OwnReport::Down(_))), "{cause:?}");
    }
}

#[test]
fn r_908_an_asked_rollback_a_refusal_and_a_try_seen_before_report_nothing() {
    let asked = Some(tried(Outcome::RolledBack(Cause::Asked)));
    let refused = Some(tried(Outcome::Refused(Cause::FileMismatch)));
    let seen = Some(tried(Outcome::RolledBack(Cause::NoCheck)));
    assert_eq!(reported(None, asked), None);
    assert_eq!(reported(None, refused), None);
    assert_eq!(reported(seen, seen), None);
    assert_eq!(reported(seen, None), None);
}
