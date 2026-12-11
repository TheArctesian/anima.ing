//! An issue or a pull request that was opened (THR-294): the opening asks, through "Who may ask",
//! and a pull request from a fork starts nothing.

use provider_github::live::activity::{Opened, PullSides, Thread};

use super::{ASKER, STRANGER, account, at, bot};
use crate::fleet::bots::{
    events::{
        found::{Activity, events_for},
        gate::{Verdict, verdict},
    },
    model::{Bot, EventKind, Reason, TriggerKind, TriggerOutcome},
};

const OURS: u64 = 1;

fn opened(id: u64, on: Thread, author: i64) -> Opened {
    Opened {
        id,
        on,
        author: account(author.unsigned_abs(), "octo"),
        body: "Please look.".to_owned(),
        created_at: at(2),
        updated_at: at(2),
    }
}

fn sides(number: u64, head: Option<u64>, base: Option<u64>) -> PullSides {
    PullSides {
        number,
        head_repository: head,
        base_repository: base,
    }
}

fn both() -> Bot {
    bot(vec![EventKind::IssueOpened, EventKind::PullRequestOpened])
}

#[test]
fn thr_294_an_opened_issue_and_pull_request_become_events_of_their_kinds() {
    let activity = Activity {
        opened: vec![
            opened(900, Thread::Issue(4), ASKER),
            opened(901, Thread::Pull(5), ASKER),
        ],
        pulls: vec![sides(5, Some(OURS), Some(OURS))],
        repository: Some(OURS),
        ..Activity::default()
    };
    let events = events_for(&both(), &activity);
    let seen: Vec<(&str, TriggerKind, &str, Option<i64>, bool)> = (events.iter())
        .map(|e| {
            (
                e.key.as_str(),
                e.kind,
                e.reference.as_str(),
                e.asker,
                e.from_fork,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (
                "opened:900",
                TriggerKind::IssueOpened,
                "issue#4",
                Some(ASKER),
                false
            ),
            (
                "opened:901",
                TriggerKind::PullRequestOpened,
                "pull#5",
                Some(ASKER),
                false
            ),
        ]
    );
    for event in &events {
        assert!(matches!(verdict(&both(), event, 0), Verdict::Waits(_)));
    }
}

#[test]
fn thr_294_an_opening_by_an_account_off_the_list_is_refused() {
    let activity = Activity {
        opened: vec![
            opened(900, Thread::Issue(4), STRANGER),
            opened(901, Thread::Pull(5), STRANGER),
        ],
        pulls: vec![sides(5, Some(OURS), Some(OURS))],
        repository: Some(OURS),
        ..Activity::default()
    };
    for event in events_for(&both(), &activity) {
        assert_eq!(
            verdict(&both(), &event, 0),
            Verdict::Refused(Reason::NotOnList)
        );
    }
}

#[test]
fn thr_294_a_pull_request_from_a_fork_or_with_a_gone_side_is_refused() {
    for (head, base, ours, fork) in [
        (Some(OURS), Some(OURS), Some(OURS), false),
        (Some(2), Some(OURS), Some(OURS), true),
        (None, Some(OURS), Some(OURS), true),
        (Some(OURS), Some(2), Some(OURS), true),
        (Some(OURS), Some(OURS), None, true),
    ] {
        let activity = Activity {
            opened: vec![opened(901, Thread::Pull(5), ASKER)],
            pulls: vec![sides(5, head, base)],
            repository: ours,
            ..Activity::default()
        };
        let events = events_for(&both(), &activity);
        assert_eq!(events[0].from_fork, fork, "{head:?} {base:?} {ours:?}");
        let refused = verdict(&both(), &events[0], 0) == Verdict::Refused(Reason::Fork);
        assert_eq!(refused, fork);
    }
}

#[test]
fn thr_294_a_pull_request_that_the_page_of_sides_does_not_name_starts_nothing() {
    let activity = Activity {
        opened: vec![opened(901, Thread::Pull(5), ASKER)],
        pulls: vec![sides(6, Some(OURS), Some(OURS))],
        repository: Some(OURS),
        ..Activity::default()
    };
    assert_eq!(events_for(&both(), &activity), []);
}

#[test]
fn thr_294_a_bot_hears_only_the_openings_that_it_listens_to() {
    let activity = Activity {
        opened: vec![
            opened(900, Thread::Issue(4), ASKER),
            opened(901, Thread::Pull(5), ASKER),
        ],
        pulls: vec![sides(5, Some(OURS), Some(OURS))],
        repository: Some(OURS),
        ..Activity::default()
    };
    let issues = events_for(&bot(vec![EventKind::IssueOpened]), &activity);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].kind, TriggerKind::IssueOpened);
    let pulls = events_for(&bot(vec![EventKind::PullRequestOpened]), &activity);
    assert_eq!(pulls.len(), 1);
    assert_eq!(pulls[0].kind, TriggerKind::PullRequestOpened);
    let mut before = activity.clone();
    before.opened[0].created_at = at(-1);
    assert_eq!(
        events_for(&bot(vec![EventKind::IssueOpened]), &before),
        [],
        "an issue opened before the bot was made is not its event"
    );
}

#[test]
fn thr_294_an_opening_names_its_author_as_a_mention_does() {
    for kind in [TriggerKind::IssueOpened, TriggerKind::PullRequestOpened] {
        assert!(kind.names_author(TriggerOutcome::Waiting));
        assert!(kind.names_author(TriggerOutcome::Refused));
    }
}
