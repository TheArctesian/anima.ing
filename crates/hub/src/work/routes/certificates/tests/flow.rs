//! The flow `DNS-01` (R-NEW-odhost44): the value of the record, the order of the steps, the
//! removal of the record also on a failure, the records that wait for removal across a restart,
//! the record of a write with no answer, the limited wait for DNS and the refusal of a name outside
//! the zone.

use std::{sync::Arc, sync::atomic::Ordering, time::Duration};

use chrono::TimeDelta;

use super::fakes::{FakeAuthority, FakeZone, KEY_AUTHORIZATION, MemoryRemovals, acme, acme_with};
use crate::work::routes::{
    certificates::{
        IssueError, Issuer,
        acme::OrderState::{Invalid, Pending, Processing, Ready, Valid},
        dns01::{Placement, RecordId, challenge_name, in_zone, txt_value},
    },
    tests::support::{FakeDns, name, now},
};

const RECORD: &str = "_acme-challenge.photos.example.com";

#[test]
fn host_038_the_value_is_base64url_of_the_sha_256_of_the_key_authorization() {
    // SHA-256("abc") is ba7816bf…f20015ad (FIPS 180-2, B.1); base64url with no padding.
    assert_eq!(
        txt_value("abc"),
        "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0"
    );
    assert_eq!(challenge_name(&name("photos.example.com")), RECORD);
}

#[test]
fn host_038_a_name_is_in_the_zone_only_at_or_below_its_domain() {
    assert!(in_zone(&name("photos.example.com"), "example.com"));
    assert!(in_zone(&name("example.com"), "Example.COM."));
    assert!(!in_zone(&name("photos.badexample.com"), "example.com"));
    assert!(!in_zone(&name("example.com.evil.org"), "example.com"));
    assert!(!in_zone(&name("photos.example.com"), ""));
}

#[test]
fn host_038_a_record_identifier_is_hex_only_because_it_goes_into_a_path() {
    assert!(RecordId::parse("0123456789abcdef0123456789abcdef").is_some());
    for refused in ["", "../zones", "ABC", "a/b", &"a".repeat(65)] {
        assert!(RecordId::parse(refused).is_none(), "{refused}");
    }
}

#[tokio::test(start_paused = true)]
async fn host_038_the_flow_writes_the_record_waits_for_it_answers_and_removes_it() {
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let issuer = acme(
        FakeAuthority::new(&[Pending, Ready, Processing, Valid]),
        &zone,
    );
    let certificate = issuer.issue(&name("photos.example.com")).await.unwrap();
    assert_eq!(certificate.not_after, now() + TimeDelta::days(90));
    let written = zone.written();
    assert_eq!(
        written,
        vec![(RECORD.to_owned(), txt_value(KEY_AUTHORIZATION))]
    );
    assert_eq!(issuer.authority.calls(), ["order", "answered", "finalise"]);
    assert_eq!(
        zone.removed().len(),
        1,
        "the record is removed after the order"
    );
}

#[tokio::test(start_paused = true)]
async fn host_038_the_record_is_removed_when_the_order_fails() {
    let dns = Arc::new(FakeDns::default());
    let refused = acme(
        FakeAuthority::new(&[Pending, Invalid]),
        &FakeZone::new(&dns),
    );
    let result = refused.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Refused)));

    let mut failing = FakeAuthority::new(&[Ready, Valid]);
    failing.refuse_download = true;
    let zone = FakeZone::new(&dns);
    let result = acme(failing, &zone)
        .issue(&name("photos.example.com"))
        .await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert_eq!(zone.removed().len(), 1);

    let zone = FakeZone::new(&dns);
    let slow = acme(FakeAuthority::new(&[]), &zone);
    let result = slow.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert_eq!(zone.removed().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn host_038_a_record_that_dns_never_shows_ends_the_order_in_a_limited_time() {
    let zone = FakeZone::hidden(&Arc::new(FakeDns::default()));
    let issuer = acme(FakeAuthority::new(&[Ready, Valid]), &zone);
    let started = tokio::time::Instant::now();
    let result = issuer.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::NotPropagated)));
    assert_eq!(
        started.elapsed(),
        Duration::from_secs(15),
        "three reads, 5 seconds apart"
    );
    assert_eq!(
        issuer.authority.calls(),
        ["order"],
        "the authority is never told"
    );
    assert_eq!(zone.removed().len(), 1);
}

#[tokio::test]
async fn host_038_a_name_outside_the_zone_is_refused_before_an_order() {
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let issuer = acme(FakeAuthority::new(&[Ready, Valid]), &zone);
    let result = issuer.issue(&name("photos.example.org")).await;
    assert!(matches!(result, Err(IssueError::OutsideZone)));
    assert_eq!(issuer.authority.calls(), Vec::<&str>::new());
    assert_eq!(zone.written(), Vec::<(String, String)>::new());
}

#[tokio::test]
async fn host_038_a_refused_record_stops_the_order_before_the_authority_is_told() {
    let zone = FakeZone::refusing(&Arc::new(FakeDns::default()));
    let issuer = acme(FakeAuthority::new(&[Ready, Valid]), &zone);
    let result = issuer.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::ZoneRefused)));
    assert_eq!(issuer.authority.calls(), ["order"]);
}

#[tokio::test(start_paused = true)]
async fn host_038_a_record_left_is_removed_before_the_next_order_and_a_full_list_stops_orders() {
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    zone.failing_removals.store(1, Ordering::SeqCst);
    let removals = Arc::new(MemoryRemovals::default());
    let issuer = acme_with(valid(), &zone, Placement::InZone, &removals);
    issuer.issue(&name("photos.example.com")).await.unwrap();
    assert_eq!(removals.count(), 1);
    issuer.issue(&name("photos.example.com")).await.unwrap();
    assert_eq!(removals.count(), 0);
    assert_eq!(zone.removed().len(), 2, "the record left and the new one");

    zone.failing_removals.store(u32::MAX, Ordering::SeqCst);
    for _ in 0..8 {
        issuer.issue(&name("photos.example.com")).await.unwrap();
    }
    let orders = issuer
        .authority
        .calls()
        .iter()
        .filter(|call| **call == "order")
        .count();
    let result = issuer.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    let after = issuer
        .authority
        .calls()
        .iter()
        .filter(|call| **call == "order")
        .count();
    assert_eq!(after, orders, "no new order while 8 records wait");
}

fn valid() -> FakeAuthority {
    let mut authority = FakeAuthority::new(&[]);
    authority.then = Valid;
    authority
}

#[tokio::test(start_paused = true)]
async fn host_038_a_record_left_before_a_restart_is_removed_by_the_next_run() {
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    zone.failing_removals.store(1, Ordering::SeqCst);
    let kept = Arc::new(MemoryRemovals::default());
    acme_with(valid(), &zone, Placement::InZone, &kept)
        .issue(&name("photos.example.com"))
        .await
        .unwrap();
    assert_eq!(kept.count(), 1, "the record that stayed is kept");

    // A new run of the hub: a new flow on the same kept records.
    let after_restart = acme_with(valid(), &zone, Placement::InZone, &kept);
    after_restart
        .issue(&name("photos.example.com"))
        .await
        .unwrap();
    assert_eq!(kept.count(), 0);
    assert_eq!(zone.removed().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn host_038_a_record_whose_write_got_no_answer_is_found_and_removed() {
    let zone = FakeZone::unanswered(&Arc::new(FakeDns::default()));
    let removals = Arc::new(MemoryRemovals::default());
    let issuer = acme_with(valid(), &zone, Placement::InZone, &removals);
    let result = issuer.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert_eq!(zone.written().len(), 1, "the zone made the record");
    assert_eq!(
        zone.removed().len(),
        1,
        "the flow found it by name and value"
    );
    assert_eq!(removals.count(), 0);
}
