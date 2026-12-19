//! H184 rotation and revocation. The credential revisions, challenges and receipts are the model of
//! `review.rs`. The H116 receipt, the H117 preview, the key without the permission and the revocation
//! of the requester key are real Hub calls.

use chrono::TimeDelta;

use super::{
    Fixture, PgPool, agent_key,
    attestation::Verifier,
    challenged,
    checks::Refusal,
    enrolled, fixture,
    review::{Mode, Review},
    start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart(
    pool: PgPool,
) {
    let hub = fixture(&pool).await;
    hub.confirm_ingress(None).await;
    let before = hub.preview(1).await;
    assert_eq!(
        before["data"]["hostingDomainWildcardPreview"]["state"],
        "DESIRED_RECORD"
    );
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Zone, &verifier).await;
    let first = challenged(&review, &hub, 1, start()).await;
    let unused = challenged(&review, &hub, 1, start()).await;
    let old = review
        .submit(&verifier.sign(&first), start())
        .await
        .unwrap();

    assert_eq!(
        review.rotate(hub.connection_id, Mode::Zone, start()).await,
        2
    );
    // The exact retry of the old receipt, and a fresh attestation for an unused challenge of
    // revision 1, both name the old credential.
    for evidence in [&first, &unused] {
        let answer = review.submit(&verifier.sign(evidence), start()).await;
        assert_eq!(answer, Err(Refusal::Superseded));
    }
    let mut renamed = challenged(&review, &hub, 2, start()).await;
    renamed.revision = 1;
    let answer = review.submit(&verifier.sign(&renamed), start()).await;
    assert_eq!(answer, Err(Refusal::Replayed));
    let second = challenged(&review, &hub, 2, start()).await;
    let new = review
        .submit(&verifier.sign(&second), start())
        .await
        .unwrap();
    assert_ne!(new.id, old.id);
    assert_eq!(new.revision, 2);
    let receipts = review.receipts(hub.connection_id).await;
    assert_eq!(receipts, vec![(old, false), (new, true)]);

    // The preview has no credential input: it is the same under both receipts, so neither its
    // digest nor its revision can show which credential an approval saw.
    assert_eq!(hub.preview(1).await, before);
    let evidence = &before["data"]["hostingDomainWildcardPreview"]["evidence"];
    assert_eq!(evidence["ownership"], "PENDING");
}

async fn assert_lifetime_refusals(review: &Review<'_>, hub: &Fixture, verifier: &Verifier) {
    let later = start() + TimeDelta::minutes(1);
    let mut revoked = challenged(review, hub, 1, start()).await;
    revoked.token.as_mut().unwrap().active = false;
    let mut expired = challenged(review, hub, 1, start()).await;
    expired.token.as_mut().unwrap().expires_at = Some(later);
    let mut early = challenged(review, hub, 1, start()).await;
    early.token.as_mut().unwrap().not_before = Some(later + TimeDelta::minutes(1));
    for (evidence, reason) in [
        (revoked, Refusal::Revoked),
        (expired, Refusal::Expired),
        (early, Refusal::Expired),
    ] {
        let answer = review.submit(&verifier.sign(&evidence), later).await;
        assert_eq!(answer, Err(reason));
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_a_revoked_token_or_requester_gets_no_receipt(pool: PgPool) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Zone, &verifier).await;
    assert_lifetime_refusals(&review, &hub, &verifier).await;
    // A current key of the operator without `HOSTING_DOMAIN_REQUEST` gets no challenge.
    let (other, _) = agent_key(&hub.hub, &hub.login, "provider reader", false).await;
    let refused = review
        .challenge(hub.connection_id, other.parse().unwrap(), start())
        .await;
    assert_eq!(refused, Err(Refusal::RequesterUnavailable));

    let pending = challenged(&review, &hub, 1, start()).await;
    hub.revoke().await;
    let answer = review.submit(&verifier.sign(&pending), start()).await;
    assert_eq!(answer, Err(Refusal::RequesterUnavailable));
    let again = review
        .challenge(hub.connection_id, hub.key_id, start())
        .await;
    assert_eq!(again, Err(Refusal::RequesterUnavailable));
    assert_eq!(review.receipts(hub.connection_id).await, Vec::new());
}
