use super::*;
use crate::answer::Access;

const NOW: i64 = 1_800_000_000;

fn judged(copied: Option<i64>, reason: Option<Reason>, job: bool) -> Health {
    let next = chrono::DateTime::from_timestamp(NOW + HOUR, 0).unwrap();
    judged_when(Due::Wait(Wait::Until(next)), (copied, reason, job))
}

fn judged_when(due: Due, (copied, reason, job): (Option<i64>, Option<Reason>, bool)) -> Health {
    let place = Chosen {
        id: Uuid::nil(),
        name: "Blue".into(),
        file_system: "aa".into(),
        model: None,
        size_bytes: None,
        folder: String::new(),
        access: Access::ReadWrite,
        added_at: NOW,
        key_made_at: None,
        key_checked_at: Some(NOW - 24 * HOUR),
        key_checked: None,
        key_pending: None,
    };
    let source = Source {
        thing: "server".parse().unwrap(),
        name: "Server settings".into(),
        folder: None,
    };
    let mut made = not_set_up(&source);
    made.copied_at = copied.map(|hours| NOW - hours * HOUR);
    made.reason = reason;
    made.job = job.then(Uuid::nil);
    made.judged(&place, due, NOW).state
}

#[test]
fn each_state_has_its_reason() {
    assert_eq!(judged(Some(5), None, false), Health::Ok);
    assert_eq!(judged(None, None, false), Health::Waiting);
    assert_eq!(judged(Some(55), None, false), Health::Late);
    assert_eq!(judged(Some(5), Some(Reason::Cancelled), false), Health::Ok);
    assert_eq!(
        judged(Some(55), Some(Reason::Cancelled), false),
        Health::Late
    );
    assert_eq!(
        judged(Some(50), Some(Reason::TargetAway), false),
        Health::TargetAway
    );
    assert_eq!(
        judged(Some(200), Some(Reason::TargetAway), false),
        Health::Late
    );
    assert_eq!(
        judged(Some(5), Some(Reason::Incomplete), false),
        Health::Incomplete
    );
    assert_eq!(
        judged(Some(5), Some(Reason::KeyRefused), false),
        Health::NeedsPerson
    );
    assert_eq!(
        judged(Some(5), Some(Reason::Internal), false),
        Health::Failed
    );
    assert_eq!(
        judged(Some(5), Some(Reason::Internal), true),
        Health::Running
    );
}

#[test]
fn a_test_that_is_missing_or_bad_is_said() {
    use crate::state::Tested;
    let at = |ago: i64| chrono::DateTime::from_timestamp(NOW - ago, 0).unwrap();
    let mut known = AtPlace::default();
    assert!(!no_good_test(&known, NOW), "there is no copy yet");
    known.test = Some(Tested {
        at: Some(at(MONTH)),
        result: TestState::FilesChecked,
        things: Vec::new(),
    });
    assert!(!no_good_test(&known, NOW));
    known.test = Some(Tested {
        at: Some(at(2 * MONTH)),
        result: TestState::FilesChecked,
        things: Vec::new(),
    });
    assert!(no_good_test(&known, NOW));
    known.test = Some(Tested {
        at: Some(at(0)),
        result: TestState::NoSpace,
        things: Vec::new(),
    });
    assert!(no_good_test(&known, NOW));
}

#[test]
fn a_sample_is_a_good_test_but_nothing_of_a_thing_is_not() {
    use crate::{
        answer::{HowTested, TestedThing},
        state::Tested,
    };
    let known = |result| AtPlace {
        test: Some(Tested {
            at: chrono::DateTime::from_timestamp(NOW, 0),
            result: TestState::PartlyChecked,
            things: vec![TestedThing {
                thing: "server".parse().unwrap(),
                result,
                at: Some(NOW),
                files: 1,
                bytes: 1,
            }],
        }),
        ..AtPlace::default()
    };
    assert!(!no_good_test(&known(HowTested::Sample), NOW));
    assert!(no_good_test(&known(HowTested::NotTested), NOW));
}

#[test]
fn a_busy_place_is_a_failure_once_a_copy_is_due() {
    let busy = (Some(20), Some(Reason::Busy), false);
    assert_eq!(judged(busy.0, busy.1, busy.2), Health::Ok);
    let later = chrono::DateTime::from_timestamp(NOW + HOUR, 0).unwrap();
    for due in [
        Due::Now,
        Due::Wait(Wait::Again(later)),
        Due::Wait(Wait::Missed(later)),
    ] {
        assert_eq!(judged_when(due, busy), Health::Failed);
    }
}
