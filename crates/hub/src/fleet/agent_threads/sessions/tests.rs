//! The book of waiting reads (THR-288, K8 Section 13.2): the time is a parameter, so no test
//! sleeps.

use std::time::Duration;

use daemon_core::wire::{SessionContent, SessionRead};
use serde_json::json;
use tokio::time::Instant;
use uuid::Uuid;

use super::reads::{Answer, Delivery, Reads, Refusal};
use crate::ids::DeviceId;

fn node(n: u128) -> DeviceId {
    DeviceId::from(Uuid::from_u128(n))
}

fn ask(read: Uuid) -> (SessionRead, Option<i64>) {
    let ask = SessionRead {
        read,
        program: "codex".to_owned(),
        id: "019a".to_owned(),
        after: None,
    };
    (ask, None)
}

fn content(device: DeviceId, read: Uuid, sequences: &[i64]) -> SessionContent {
    let entries: Vec<_> = sequences
        .iter()
        .map(|n| json!({ "sequence": n, "content": { "change": "said", "text": "PRIVATE" } }))
        .collect();
    serde_json::from_value(json!({
        "device": Uuid::from(device), "read": read, "state": "read", "entries": entries,
    }))
    .unwrap()
}

#[test]
fn thr_288_a_node_that_never_asked_for_reads_is_down() {
    let reads = Reads::default();
    let refused = reads
        .ask(node(1), ask(Uuid::new_v4()), Instant::now())
        .err();
    assert_eq!(refused, Some(Refusal::NodeDown));
}

#[test]
fn thr_288_a_node_is_up_while_it_polls_and_for_35_seconds_after_its_last_poll_began() {
    let reads = Reads::default();
    let start = Instant::now();
    let poll = reads.poll(node(1), start).unwrap();
    let later = start + Duration::from_secs(120);
    assert!(
        reads.ask(node(1), ask(Uuid::new_v4()), later).is_ok(),
        "open poll"
    );
    drop(poll);
    let soon = start + Duration::from_secs(35);
    assert!(reads.ask(node(1), ask(Uuid::new_v4()), soon).is_ok());
    let gone = start + Duration::from_secs(36);
    let refused = reads.ask(node(1), ask(Uuid::new_v4()), gone).err();
    assert_eq!(refused, Some(Refusal::NodeDown));
}

#[test]
fn k8_13_a_node_holds_one_poll_at_once() {
    let reads = Reads::default();
    let now = Instant::now();
    let first = reads.poll(node(1), now).unwrap();
    assert!(reads.poll(node(1), now).is_none());
    assert!(reads.poll(node(2), now).is_some(), "another node is apart");
    drop(first);
    assert!(reads.poll(node(1), now).is_some());
}

#[tokio::test]
async fn thr_288_a_read_rings_its_node_and_is_offered_once() {
    let reads = Reads::default();
    let now = Instant::now();
    let poll = reads.poll(node(1), now).unwrap();
    let read = Uuid::new_v4();
    let _pending = reads.ask(node(1), ask(read), now).unwrap();
    tokio::time::timeout(Duration::from_secs(1), poll.bell.notified())
        .await
        .expect("the read rings the node's poll");
    let offered = reads.offer(node(1));
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].read, read);
    assert!(reads.offer(node(1)).is_empty(), "offered once");
    assert!(reads.offer(node(2)).is_empty(), "only to its node");
}

#[tokio::test]
async fn thr_288_content_reaches_the_read_that_asked_and_no_other() {
    let reads = Reads::default();
    let now = Instant::now();
    let _poll = reads.poll(node(1), now).unwrap();
    let read = Uuid::new_v4();
    let mut pending = reads.ask(node(1), ask(read), now).unwrap();
    let from_other = reads.deliver(node(2), content(node(2), read, &[1]));
    assert_eq!(from_other, Delivery::Unasked, "another node cannot answer");
    let unknown = reads.deliver(node(1), content(node(1), Uuid::new_v4(), &[1]));
    assert_eq!(unknown, Delivery::Unasked);
    assert_eq!(
        reads.deliver(node(1), content(node(1), read, &[1, 2])),
        Delivery::Taken
    );
    let Ok(Answer::Content(given)) = (&mut pending.answer).await else {
        panic!("the read gets its content");
    };
    assert_eq!(given.entries.len(), 2);
    let again = reads.deliver(node(1), content(node(1), read, &[3]));
    assert_eq!(again, Delivery::Unasked, "a read takes one answer");
}

#[tokio::test]
async fn k8_13_content_that_breaks_the_rules_ends_the_read_as_broken() {
    let reads = Reads::default();
    let now = Instant::now();
    let _poll = reads.poll(node(1), now).unwrap();
    let read = Uuid::new_v4();
    let mut pending = reads.ask(node(1), ask(read), now).unwrap();
    let out_of_order = content(node(1), read, &[2, 1]);
    assert_eq!(reads.deliver(node(1), out_of_order), Delivery::Broken);
    assert!(matches!((&mut pending.answer).await, Ok(Answer::Broken)));
}

#[test]
fn thr_288_a_dropped_read_leaves_nothing_behind() {
    let reads = Reads::default();
    let now = Instant::now();
    let _poll = reads.poll(node(1), now).unwrap();
    let read = Uuid::new_v4();
    drop(reads.ask(node(1), ask(read), now).unwrap());
    assert!(matches!(reads.offer(node(1)).as_slice(), []));
    let late = reads.deliver(node(1), content(node(1), read, &[1]));
    assert_eq!(
        late,
        Delivery::Unasked,
        "the hub drops content nobody waits for"
    );
}

#[test]
fn k8_13_the_book_holds_at_most_4_reads_of_a_node_and_16_in_all() {
    let reads = Reads::default();
    let now = Instant::now();
    let polls: Vec<_> = (1..=5).map(|n| reads.poll(node(n), now).unwrap()).collect();
    let mut held: Vec<_> = (0..4)
        .map(|_| reads.ask(node(1), ask(Uuid::new_v4()), now).unwrap())
        .collect();
    let fifth = reads.ask(node(1), ask(Uuid::new_v4()), now).err();
    assert_eq!(fifth, Some(Refusal::Busy));
    for n in 2..=4 {
        for _ in 0..4 {
            held.push(reads.ask(node(n), ask(Uuid::new_v4()), now).unwrap());
        }
    }
    let seventeenth = reads.ask(node(5), ask(Uuid::new_v4()), now).err();
    assert_eq!(seventeenth, Some(Refusal::Busy));
    held.pop();
    assert!(reads.ask(node(5), ask(Uuid::new_v4()), now).is_ok());
    drop(polls);
}
