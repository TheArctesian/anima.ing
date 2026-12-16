//! The mailbox of the tree: at-most-once delivery, the routes and the known reports.

use super::{Delivery, Letter, LetterKind, MOST_LETTERS, Mailbox, Route, Target, route};
use crate::control::RunState;
use crate::tree::Envelope;
use uuid::Uuid;

fn letter(n: u128, from: u128, to: u128, kind: LetterKind) -> Letter {
    Letter {
        id: Uuid::from_u128(n),
        envelope: Envelope::seal((Uuid::from_u128(from), Uuid::from_u128(to)), 1, kind, "hi"),
        state: Delivery::Queued,
        posted: chrono::DateTime::UNIX_EPOCH,
        why: None,
    }
}

#[test]
fn thr_201_a_letter_is_delivered_at_most_once_across_a_retry() {
    let mut mail = Mailbox::default();
    mail.post(letter(1, 10, 20, LetterKind::Message))
        .expect("room");
    let id = Uuid::from_u128(1);
    assert!(mail.take(id).is_some(), "the first take writes it");
    assert!(mail.take(id).is_none(), "a retry writes nothing");
    mail.not_written(id, "the holder did not take the line");
    assert!(
        mail.take(id).is_none(),
        "a failed write is not written again"
    );
    assert_eq!(mail.next_for(Uuid::from_u128(20)), None);
    // A record that was saved and read back keeps the state, so a restart writes nothing.
    let saved = serde_json::to_string(&mail).expect("saved");
    let mut again: Mailbox = serde_json::from_str(&saved).expect("read");
    assert!(again.take(id).is_none());
}

#[test]
fn thr_201_a_letter_never_interrupts_and_no_agent_steers_a_bypass_thread() {
    let at = |state, bypass, steers| {
        route(Target {
            state,
            bypass,
            steers,
        })
    };
    assert_eq!(at(RunState::Idle, true, false), Route::NextTurn);
    assert_eq!(at(RunState::Working, false, true), Route::Steer);
    assert_eq!(at(RunState::Working, true, true), Route::Wait);
    assert_eq!(at(RunState::Working, false, false), Route::Wait);
    assert_eq!(at(RunState::NeedsYou, false, true), Route::Wait);
    assert_eq!(at(RunState::Stopped, false, true), Route::Hold);
}

#[test]
fn thr_201_a_reply_answers_the_question_and_a_held_letter_waits_again() {
    let mut mail = Mailbox::default();
    mail.post(letter(1, 10, 20, LetterKind::Question))
        .expect("room");
    assert!(mail.take(Uuid::from_u128(1)).is_some());
    mail.post(letter(2, 20, 10, LetterKind::Message))
        .expect("room");
    assert_eq!(
        mail.of(&[Uuid::from_u128(10)]).next().map(|l| l.state),
        Some(Delivery::Answered)
    );
    assert!(mail.hold_for(Uuid::from_u128(10), "stopped"));
    assert!(!mail.hold_for(Uuid::from_u128(10), "still stopped"));
    assert_eq!(
        mail.next_for(Uuid::from_u128(10)).map(|l| l.state),
        Some(Delivery::Held)
    );
    mail.release(&[Uuid::from_u128(10)]);
    assert_eq!(
        mail.next_for(Uuid::from_u128(10)).map(|l| l.state),
        Some(Delivery::Queued)
    );
}

#[test]
fn thr_201_a_full_mailbox_keeps_the_letters_that_wait() {
    let mut mail = Mailbox::default();
    for n in 0..MOST_LETTERS {
        mail.post(letter(n as u128, 10, 20, LetterKind::Message))
            .expect("room");
    }
    assert!(
        mail.post(letter(9999, 10, 20, LetterKind::Message))
            .is_err()
    );
    assert!(mail.take(Uuid::from_u128(0)).is_some());
    mail.post(letter(9999, 10, 20, LetterKind::Message))
        .expect("the delivered one went");
}

/// The acceptance note of TH84: a report is known by its child and its completed turn. A
/// write that failed and a retry of the post cannot give it to the next turn or a sibling.
#[test]
fn th84_a_report_is_known_by_its_child_and_turn_across_an_interrupted_delivery() {
    let (child, sibling, parent) = (10, 11, 20);
    let report = |n: u128, from: u128, turn: u64| Letter {
        id: Uuid::from_u128(n),
        envelope: Envelope::seal(
            (Uuid::from_u128(from), Uuid::from_u128(parent)),
            turn,
            LetterKind::Report,
            "Now true: x",
        ),
        state: Delivery::Queued,
        posted: chrono::DateTime::UNIX_EPOCH,
        why: None,
    };
    let mut mail = Mailbox::default();
    mail.post(report(1, child, 1)).expect("room");
    mail.post(report(2, child, 2)).expect("room");
    // The write of the first is interrupted: it was taken, so it is never written again.
    assert!(mail.take(Uuid::from_u128(1)).is_some());
    mail.not_written(Uuid::from_u128(1), "the holder went away");
    // The retry of the post of the first, with a new letter ID, is the same report.
    mail.post(report(3, child, 1)).expect("room");
    // A sibling's report of the same turn number is a report of its own.
    mail.post(report(4, sibling, 1)).expect("room");
    let reports: Vec<(u128, u64, Delivery)> = mail
        .of(&[Uuid::from_u128(parent)])
        .map(|l| (l.envelope.from.as_u128(), l.envelope.turn, l.state))
        .collect();
    assert_eq!(
        reports,
        [
            (child, 1, Delivery::Dropped),
            (child, 2, Delivery::Queued),
            (sibling, 1, Delivery::Queued)
        ]
    );
    let next = mail
        .next_for(Uuid::from_u128(parent))
        .expect("a letter waits");
    assert_eq!(
        (next.envelope.from.as_u128(), next.envelope.turn),
        (child, 2)
    );
}

#[test]
fn thr_110_the_last_report_is_the_newest_report_of_the_thread() {
    let mut mail = Mailbox::default();
    mail.post(letter(1, 10, 20, LetterKind::Report))
        .expect("room");
    mail.post(letter(2, 10, 20, LetterKind::Message))
        .expect("room");
    let mut later = letter(3, 10, 20, LetterKind::Report);
    later.envelope.turn = 2;
    mail.post(later).expect("room");
    assert_eq!(
        mail.last_report(Uuid::from_u128(10)).map(|l| l.id),
        Some(Uuid::from_u128(3))
    );
    assert!(mail.last_report(Uuid::from_u128(20)).is_none());
}
