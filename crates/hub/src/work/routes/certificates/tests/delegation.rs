//! The challenge through a zone of the challenges (R-NEW-h22poolzone): the hub follows the
//! `CNAME` of `_acme-challenge.<name>` and writes the record at its target, only below the zone
//! that it holds a token for; a missing `CNAME` or one that points elsewhere stops the order
//! before the authority is asked.

use std::sync::Arc;

use proptest::prelude::*;

use super::fakes::{
    CHALLENGE_ZONE, FakeAuthority, FakeZone, KEY_AUTHORIZATION, MemoryRemovals, acme_with,
};
use crate::work::routes::{
    certificates::{
        IssueError, Issuer,
        acme::OrderState::{Ready, Valid},
        dns01::{Placement, delegated_target, txt_value},
    },
    tests::support::{FakeDns, name},
};

/// A name of a customer, in a zone that the hub holds no token for.
const NAME: &str = "photos.customer.org";
const CHALLENGE: &str = "_acme-challenge.photos.customer.org";

fn delegated_zone(target: Option<&str>) -> Arc<FakeZone> {
    let dns = Arc::new(FakeDns::default());
    if let Some(target) = target {
        dns.set_cname(CHALLENGE, target);
    }
    FakeZone::of_challenges(&dns)
}

#[test]
fn host_038_a_target_must_be_a_name_strictly_below_the_zone_of_the_challenges() {
    let zone = "hub-7.acme.example.net";
    assert_eq!(
        delegated_target("Photos.Hub-7.Acme.Example.NET.", zone).as_deref(),
        Some("photos.hub-7.acme.example.net")
    );
    for refused in [
        "hub-7.acme.example.net",
        "photos.hub-8.acme.example.net",
        "photos.evilhub-7.acme.example.net",
        "hub-7.acme.example.net.evil.org",
        "photos..hub-7.acme.example.net",
        "pho tos.hub-7.acme.example.net",
        "",
    ] {
        assert_eq!(delegated_target(refused, zone), None, "{refused}");
    }
    assert_eq!(delegated_target("photos.example.net", ""), None);
}

proptest! {
    /// Whatever DNS answers, an accepted target is below the zone and is a plain name.
    #[test]
    fn host_038_an_accepted_target_is_always_below_the_zone(target in "\\PC{0,300}") {
        if let Some(accepted) = delegated_target(&target, CHALLENGE_ZONE) {
            let suffix = format!(".{CHALLENGE_ZONE}");
            prop_assert!(accepted.ends_with(&suffix));
            prop_assert!(accepted.len() <= 253);
            prop_assert!(accepted
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)));
        }
    }
}

#[tokio::test(start_paused = true)]
async fn host_038_the_record_goes_to_the_target_of_the_cname_in_the_zone_of_the_challenges() {
    let zone = delegated_zone(Some("photos-customer-org.hub-7.acme.example.net."));
    let removals = Arc::new(MemoryRemovals::default());
    let issuer = acme_with(
        FakeAuthority::new(&[Ready, Valid]),
        &zone,
        Placement::Delegated,
        &removals,
    );
    issuer.issue(&name(NAME)).await.unwrap();
    assert_eq!(
        zone.written(),
        [(
            "photos-customer-org.hub-7.acme.example.net".to_owned(),
            txt_value(KEY_AUTHORIZATION)
        )]
    );
    assert_eq!(zone.removed().len(), 1);
    assert_eq!(removals.count(), 0);
}

#[tokio::test]
async fn host_038_a_missing_or_foreign_cname_stops_the_order_before_the_authority() {
    for target in [
        None,
        Some("photos.customer.org.evil.example.org."),
        Some("hub-7.acme.example.net."),
        Some("photos.hub-8.acme.example.net."),
    ] {
        let zone = delegated_zone(target);
        let removals = Arc::new(MemoryRemovals::default());
        let issuer = acme_with(
            FakeAuthority::new(&[Ready, Valid]),
            &zone,
            Placement::Delegated,
            &removals,
        );
        let result = issuer.issue(&name(NAME)).await;
        assert!(
            matches!(result, Err(IssueError::NotDelegated)),
            "{target:?}"
        );
        assert_eq!(issuer.authority.calls(), Vec::<&str>::new());
        assert_eq!(zone.written(), Vec::<(String, String)>::new());
    }
}

#[tokio::test]
async fn host_038_a_failed_lookup_of_the_cname_stops_the_order() {
    let zone = delegated_zone(Some("photos.hub-7.acme.example.net."));
    zone.dns.fail(CHALLENGE);
    let removals = Arc::new(MemoryRemovals::default());
    let issuer = acme_with(
        FakeAuthority::new(&[Ready, Valid]),
        &zone,
        Placement::Delegated,
        &removals,
    );
    let result = issuer.issue(&name(NAME)).await;
    assert!(matches!(result, Err(IssueError::NotDelegated)));
    assert_eq!(issuer.authority.calls(), Vec::<&str>::new());
}
