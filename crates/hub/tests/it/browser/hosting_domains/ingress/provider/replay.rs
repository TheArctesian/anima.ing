//! H184 model test: an old or replayed attestation. Only the exact retry of an accepted
//! attestation gets its receipt again, and it never gets a second receipt.

use chrono::TimeDelta;
use uuid::Uuid;

use super::{
    PgPool, ZONE,
    attestation::{Attestation, Verifier},
    challenged,
    checks::Refusal,
    enrolled, fixture,
    review::Mode,
    start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_an_old_or_replayed_attestation_never_gets_a_new_receipt(pool: PgPool) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Zone, &verifier).await;
    let minutes = |count| start() + TimeDelta::minutes(count);

    // An attestation that waited past the five minutes of its challenge is old.
    let old = challenged(&review, &hub, 1, start()).await;
    let late = review.submit(&verifier.sign(&old), minutes(6)).await;
    assert_eq!(late, Err(Refusal::Stale));
    // An attestation observed before its challenge existed was not made for it.
    let mut predated = challenged(&review, &hub, 1, minutes(1)).await;
    predated.observed_at = start();
    let early = review.submit(&verifier.sign(&predated), minutes(2)).await;
    assert_eq!(early, Err(Refusal::Stale));
    // An attestation observed after the Hub time was not made by this observation.
    let mut ahead = challenged(&review, &hub, 1, minutes(1)).await;
    ahead.observed_at = minutes(2);
    let future = review.submit(&verifier.sign(&ahead), minutes(1)).await;
    assert_eq!(future, Err(Refusal::Stale));
    // A challenge that this Hub never issued.
    let unknown = Attestation::narrow(Uuid::new_v4(), 1, ZONE, minutes(2));
    let foreign = review.submit(&verifier.sign(&unknown), minutes(2)).await;
    assert_eq!(foreign, Err(Refusal::Replayed));

    let first = challenged(&review, &hub, 1, minutes(2)).await;
    let receipt = review
        .submit(&verifier.sign(&first), minutes(3))
        .await
        .unwrap();
    // A different attestation for the used challenge, also signed by the pinned verifier.
    let mut variant = first.clone();
    variant.observed_at = minutes(3);
    let second = review.submit(&verifier.sign(&variant), minutes(3)).await;
    assert_eq!(second, Err(Refusal::Replayed));
    // The exact retry, also after the challenge expired, gets the original receipt only.
    for at in [minutes(3), minutes(30)] {
        let retry = review.submit(&verifier.sign(&first), at).await;
        assert_eq!(retry, Ok(receipt));
    }
    assert_eq!(
        review.receipts(hub.connection_id).await,
        vec![(receipt, true)]
    );
}
