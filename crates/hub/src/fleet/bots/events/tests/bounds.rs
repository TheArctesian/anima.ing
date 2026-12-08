//! What the hub keeps of the events of strangers and of old events (TH198, findings 2 and 3).

use chrono::TimeDelta;
use provider_github::live::activity::{Opened, Thread};

use super::{ASKER, account, all_kinds, at, comment};
use crate::fleet::bots::{
    events::{
        found::{Activity, HORIZON, events_for, unedited},
        gate::{REFUSED_MOST, Verdict, recorded},
    },
    model::Reason,
};

#[test]
fn th198_an_issue_whose_text_changed_after_it_was_opened_starts_nothing() {
    let opened = |updated| Opened {
        id: 4,
        on: Thread::Issue(4),
        author: account(ASKER.unsigned_abs(), "octo"),
        body: "@anima-fix go".to_owned(),
        created_at: at(2),
        updated_at: at(updated),
    };
    let activity = |updated| Activity {
        opened: vec![opened(updated)],
        ..Activity::default()
    };
    assert_eq!(events_for(&all_kinds(), &activity(2)).len(), 1);
    assert_eq!(events_for(&all_kinds(), &activity(3)), []);
    assert!(unedited(at(2), at(2)) && !unedited(at(2), at(3)));
}

#[test]
fn th198_an_event_older_than_the_horizon_starts_nothing() {
    let activity = |minute| Activity {
        comments: vec![comment(11, account(501, "octo"), "@anima-fix go", minute)],
        horizon: at(5),
        ..Activity::default()
    };
    assert_eq!(events_for(&all_kinds(), &activity(4)), []);
    assert_eq!(events_for(&all_kinds(), &activity(5)).len(), 1);
    assert_eq!(HORIZON, TimeDelta::days(2));
}

#[test]
fn th198_the_refusals_of_strangers_past_the_cap_are_not_recorded() {
    let stranger = Verdict::Refused(Reason::NotOnList);
    let fork = Verdict::Refused(Reason::Fork);
    let full = Verdict::Refused(Reason::PendingFull);
    let waits = Verdict::Waits(Reason::TermsNotConfirmed);
    assert!(recorded(stranger, REFUSED_MOST - 1));
    assert!(!recorded(stranger, REFUSED_MOST));
    assert!(!recorded(fork, REFUSED_MOST + 5));
    assert!(recorded(full, REFUSED_MOST * 10));
    assert!(recorded(waits, REFUSED_MOST * 10));
    assert!(recorded(
        Verdict::Skipped(Reason::Paused),
        REFUSED_MOST * 10
    ));
}
