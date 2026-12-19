//! H184 model tests: incomplete evidence, evidence of a different zone, account or connector, and
//! evidence that no pinned verifier signed. A refusal keeps the challenge for a complete attestation.

use serde_json::json;

use super::{
    PgPool,
    attestation::{Attestation, Connector, Verifier, Zone},
    challenged,
    checks::{Part, Refusal},
    enrolled, fixture,
    review::Mode,
    start,
};

type Change = fn(&mut Attestation);

fn missing_parts() -> [(Change, Part); 8] {
    [
        (|a| a.account = None, Part::Account),
        (|a| a.token = None, Part::Token),
        (|a| a.credential = None, Part::Credential),
        // This case depends on option A of item c of OD-HOST-118. With option B, delete it.
        (
            |a| a.token.as_mut().unwrap().expires_at = None,
            Part::Expiry,
        ),
        (|a| a.policy = None, Part::Policy),
        (|a| a.policy = Some(Vec::new()), Part::Policy),
        (|a| a.zone = None, Part::Zone),
        (|a| a.connector = None, Part::Connector),
    ]
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_incomplete_evidence_names_the_first_missing_part(pool: PgPool) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Tunnel, &verifier).await;
    let complete = challenged(&review, &hub, 1, start()).await.with_connector();
    for (change, part) in missing_parts() {
        let mut evidence = complete.clone();
        change(&mut evidence);
        let answer = review.submit(&verifier.sign(&evidence), start()).await;
        assert_eq!(answer, Err(Refusal::Incomplete(part)));
    }
    let receipt = review
        .submit(&verifier.sign(&complete), start())
        .await
        .unwrap();
    assert_eq!(
        review.receipts(hub.connection_id).await,
        vec![(receipt, true)]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused(
    pool: PgPool,
) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Tunnel, &verifier).await;
    let complete = challenged(&review, &hub, 1, start()).await.with_connector();
    let foreign = |zone: &str, account: &str, connector: &str| {
        let mut evidence = complete.clone();
        evidence.zone = Some(Zone {
            name: zone.into(),
            account: account.into(),
            ..evidence.zone.unwrap()
        });
        evidence.connector = Some(Connector {
            id: "tunnel-9".into(),
            account: connector.into(),
        });
        evidence
    };
    for (evidence, reason) in [
        (
            foreign("other.test", "account-7", "account-7"),
            Refusal::ZoneMismatch,
        ),
        (
            foreign("example.test", "account-8", "account-7"),
            Refusal::AccountMismatch,
        ),
        (
            foreign("example.test", "account-7", "account-8"),
            Refusal::ForeignConnector,
        ),
    ] {
        assert_eq!(
            review.submit(&verifier.sign(&evidence), start()).await,
            Err(reason)
        );
    }

    let impostor = Verifier::new("verifier-1");
    let unpinned = Verifier::new("verifier-2");
    let mut altered = verifier.sign(&complete);
    altered.body = serde_json::to_vec(&foreign("example.test", "account-7", "account-7")).unwrap();
    for signed in [impostor.sign(&complete), unpinned.sign(&complete), altered] {
        assert_eq!(
            review.submit(&signed, start()).await,
            Err(Refusal::UntrustedVerifier)
        );
    }
    // A member that the review does not know, such as a credential, makes the body unreadable.
    let mut body = serde_json::to_value(&complete).unwrap();
    body["secret"] = json!("synthetic-not-a-token");
    let smuggled = verifier.sign_body(serde_json::to_vec(&body).unwrap());
    assert_eq!(
        review.submit(&smuggled, start()).await,
        Err(Refusal::Unreadable)
    );

    let receipt = review
        .submit(&verifier.sign(&complete), start())
        .await
        .unwrap();
    assert_eq!(
        review.receipts(hub.connection_id).await,
        vec![(receipt, true)]
    );
}
