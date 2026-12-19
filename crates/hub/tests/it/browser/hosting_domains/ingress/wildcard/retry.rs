//! H173 retry rules on the model of `ledger.rs` (its assumptions are there): only the exact retry
//! by an active requester with a current snapshot gets a receipt again. Delete these tests when the
//! tests of a real hostname hold land. No test makes an outbound connection or changes a route.

use uuid::Uuid;

use super::{
    PgPool,
    ledger::{Draft, Ledger, Refusal, Step},
    recovery::receipts,
    requesters::{DOCS, GIT, MEDIA, requesters},
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    let first = hub.parent.draft(GIT, Uuid::new_v4());
    let original = ledger.draft(first, None).await.unwrap();
    assert_eq!(ledger.draft(first, None).await, Ok(original));
    let changed = Draft {
        snapshot: &hub.child.snapshot,
        ..first
    };
    assert_eq!(ledger.draft(changed, None).await, Err(Refusal::Held));

    // A newer ingress revision makes the reviewed snapshot stale, and the attempt did not review
    // the newer one.
    let newer = hub.reviewed(&hub.parent, 1).await;
    assert_eq!(ledger.draft(first, None).await, Err(Refusal::StaleEvidence));
    let renewed = Draft {
        snapshot: &newer.snapshot,
        ingress: newer.ingress,
        ..first
    };
    assert_eq!(ledger.draft(renewed, None).await, Err(Refusal::Held));
    assert_eq!(receipts(&pool, GIT).await, [original]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_a_revoked_requester_gets_no_receipt_on_any_retry(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    let sealed = hub.child.draft(MEDIA, Uuid::new_v4());
    let receipt = ledger.draft(sealed, None).await.unwrap();
    let uncertain = hub.child.draft(DOCS, Uuid::new_v4());
    assert_eq!(
        ledger.draft(uncertain, Some(Step::Hold)).await,
        Err(Refusal::Interrupted)
    );
    hub.revoke(&hub.child).await;

    for retry in [sealed, uncertain] {
        assert_eq!(
            ledger.draft(retry, None).await,
            Err(Refusal::Unauthenticated),
            "{retry:?}"
        );
    }
    let (media, docs) = (
        hub.parent.draft(MEDIA, Uuid::new_v4()),
        hub.parent.draft(DOCS, Uuid::new_v4()),
    );
    assert_eq!(ledger.draft(media, None).await, Err(Refusal::Held));
    assert_eq!(ledger.draft(docs, None).await, Err(Refusal::NameUncertain));
    assert_eq!(receipts(&pool, MEDIA).await, [receipt]);
}
