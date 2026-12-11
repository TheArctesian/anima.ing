//! The book of copy requests at times that the test sets (CQ-021): a request is single use, ends
//! after [`LIFE`], is bounded, binds the node and the program, and ends when the hub stops.

use std::time::Duration;

use daemon_core::wire::{SignInBytes, SignInCopy, SignInCopyState, SignInRequest};
use tokio::time::Instant;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{Answer, CopyRequests, Delivery, LIFE, MOST_OPEN, Refusal};
use crate::{fleet::bots::model::Program, ids::DeviceId};

fn node(n: u128) -> DeviceId {
    DeviceId::from(Uuid::from_u128(n))
}

fn sign_in() -> SignInBytes {
    SignInBytes::new(Zeroizing::new(br#"{"token":"x"}"#.to_vec())).unwrap()
}

fn sent(device: DeviceId, request: &SignInRequest) -> SignInCopy {
    SignInCopy::sent(device.into(), request, &sign_in())
}

#[test]
fn th205_a_node_that_held_no_request_is_not_up() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let refused = book.ask((node(1), Program::Codex), Uuid::from_u128(9), now);
    assert_eq!(refused.err(), Some(Refusal::NotUp));
}

#[test]
fn th205_a_node_stays_up_35_seconds_after_its_last_long_request() {
    let book = CopyRequests::default();
    let start = Instant::now();
    drop(book.hold(node(1), start).unwrap());
    let within = start + Duration::from_secs(35);
    assert!(
        book.ask((node(1), Program::Codex), Uuid::from_u128(1), within)
            .is_ok()
    );
    let after = start + Duration::from_secs(36);
    let late = book.ask((node(1), Program::Codex), Uuid::from_u128(2), after);
    assert_eq!(late.err(), Some(Refusal::NotUp));
}

#[test]
fn th205_one_long_request_for_each_node() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let first = book.hold(node(1), now).unwrap();
    assert!(book.hold(node(1), now).is_none());
    assert!(book.hold(node(2), now).is_some());
    drop(first);
    assert!(book.hold(node(1), now).is_some());
}

#[tokio::test]
async fn th205_a_request_is_single_use_and_bound_to_its_node_and_program() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let _hold = book.hold(node(1), now).unwrap();
    let mut waiting = book
        .ask((node(1), Program::Codex), Uuid::from_u128(7), now)
        .unwrap();
    let request = book.offer(node(1), now).unwrap();
    assert!(book.offer(node(1), now).is_none(), "offered one time");
    assert_eq!(request.program, "codex");

    assert_eq!(
        book.deliver(node(2), &sent(node(2), &request), now),
        Delivery::Unasked
    );
    let mut other = SignInCopy::declined(node(1).into(), &request, SignInCopyState::Off);
    other.program = "claude_code".to_owned();
    assert_eq!(book.deliver(node(1), &other, now), Delivery::Unasked);

    assert_eq!(
        book.deliver(node(1), &sent(node(1), &request), now),
        Delivery::Taken
    );
    assert_eq!(
        book.deliver(node(1), &sent(node(1), &request), now),
        Delivery::Unasked
    );
    assert!(matches!((&mut waiting.answer).await, Ok(Answer::Sent(_))));
}

#[test]
fn th205_a_request_ends_after_its_life() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let _hold = book.hold(node(1), now).unwrap();
    let _waiting = book
        .ask((node(1), Program::Codex), Uuid::from_u128(7), now)
        .unwrap();
    let late = now + LIFE + Duration::from_secs(1);
    assert!(book.offer(node(1), late).is_none());
    let request = SignInRequest {
        request: Uuid::from_u128(7),
        program: "codex".to_owned(),
    };
    assert_eq!(
        book.deliver(node(1), &sent(node(1), &request), late),
        Delivery::Unasked
    );
}

#[test]
fn th205_the_book_holds_one_request_for_each_node_and_four_in_all() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let mut open = Vec::new();
    for n in 1..=5_u128 {
        let _hold = book.hold(node(n), now).unwrap();
    }
    for n in 1..=4_u128 {
        open.push(
            book.ask((node(n), Program::Codex), Uuid::from_u128(n), now)
                .unwrap(),
        );
    }
    assert_eq!(open.len(), MOST_OPEN);
    let again = book.ask((node(1), Program::ClaudeCode), Uuid::from_u128(11), now);
    assert_eq!(again.err(), Some(Refusal::Busy));
    let fifth = book.ask((node(5), Program::Codex), Uuid::from_u128(5), now);
    assert_eq!(fifth.err(), Some(Refusal::Busy));
    open.pop();
    assert!(
        book.ask((node(5), Program::Codex), Uuid::from_u128(5), now)
            .is_ok(),
        "a dropped wait leaves the book"
    );
}

#[tokio::test]
async fn th205_a_broken_copy_ends_its_request_as_unavailable() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let _hold = book.hold(node(1), now).unwrap();
    let mut waiting = book
        .ask((node(1), Program::Codex), Uuid::from_u128(7), now)
        .unwrap();
    let request = book.offer(node(1), now).unwrap();
    let mut broken = sent(node(1), &request);
    broken.state = SignInCopyState::Missing;
    assert_eq!(book.deliver(node(1), &broken, now), Delivery::Broken);
    assert!(matches!(
        (&mut waiting.answer).await,
        Ok(Answer::Unavailable)
    ));
}

#[tokio::test]
async fn th205_the_hub_stopping_ends_each_request_and_takes_no_more() {
    let book = CopyRequests::default();
    let now = Instant::now();
    let _hold = book.hold(node(1), now).unwrap();
    let mut waiting = book
        .ask((node(1), Program::Codex), Uuid::from_u128(7), now)
        .unwrap();
    book.close();
    assert!(matches!(
        (&mut waiting.answer).await,
        Ok(Answer::Unavailable)
    ));
    assert!(book.hold(node(2), now).is_none());
    let refused = book.ask((node(1), Program::Codex), Uuid::from_u128(8), now);
    assert_eq!(refused.err(), Some(Refusal::Busy));
}
