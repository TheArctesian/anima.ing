//! H173 interrupted commits, recovery revisions and the retirement of a revoked orphan, on the
//! model of `ledger.rs` (its assumptions are there). A Hub has one operator account, so the
//! sessions are synthetic signed-in browser sessions of that operator. Delete these tests when the
//! tests of a real hostname hold land. No test makes an outbound connection or changes a route.

use serde_json::json;
use uuid::Uuid;

use super::{
    PgPool,
    ledger::{Ledger, Refusal, Step},
    recovery::{Retirement, confirm, prepare, receipts, retire, witnessed},
    requesters::{DOCS, GIT, MEDIA, requesters},
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_an_unguarded_commit_interrupted_after_the_hold_strands_the_name(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::unguarded(&pool);
    let first = hub.parent.draft(GIT, Uuid::new_v4());
    assert_eq!(
        ledger.draft(first, Some(Step::Hold)).await,
        Err(Refusal::Interrupted)
    );
    assert_eq!(ledger.draft(first, None).await, Err(Refusal::Held));
    assert_eq!(receipts(&pool, GIT).await, Vec::<Uuid>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_each_interrupted_step_holds_only_its_name_until_the_exact_retry(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    for (step, other) in [
        (Step::Intent, Refusal::NameUncertain),
        (Step::Hold, Refusal::NameUncertain),
        (Step::Receipt, Refusal::NameUncertain),
        (Step::Seal, Refusal::Held),
    ] {
        let name = format!("{step:?}.apps.example.test").to_lowercase();
        let first = hub.parent.draft(&name, Uuid::new_v4());
        assert_eq!(
            ledger.draft(first, Some(step)).await,
            Err(Refusal::Interrupted)
        );
        let second = hub.child.draft(&name, Uuid::new_v4());
        assert_eq!(ledger.draft(second, None).await, Err(other), "{step:?}");
        let sibling = format!("sibling-{name}");
        assert!(
            ledger
                .draft(hub.child.draft(&sibling, Uuid::new_v4()), None)
                .await
                .is_ok()
        );

        let original = witnessed(&pool, first.attempt).await;
        assert_eq!(ledger.draft(first, None).await, Ok(original), "{step:?}");
        assert_eq!(ledger.draft(first, None).await, Ok(original), "{step:?}");
        assert_eq!(receipts(&pool, &name).await, [original], "{step:?}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_two_uncertain_names_withhold_all_drafts_until_a_second_session_confirms(
    pool: PgPool,
) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    let git = hub.parent.draft(GIT, Uuid::new_v4());
    let media = hub.child.draft(MEDIA, Uuid::new_v4());
    assert_eq!(
        ledger.draft(git, Some(Step::Hold)).await,
        Err(Refusal::Interrupted)
    );
    assert_eq!(
        ledger.draft(media, Some(Step::Receipt)).await,
        Err(Refusal::Interrupted)
    );
    let docs = hub.child.draft(DOCS, Uuid::new_v4());
    for withheld in [docs, git] {
        assert_eq!(
            ledger.draft(withheld, None).await,
            Err(Refusal::RecoveryUnverified)
        );
    }
    assert_eq!(
        hub.guidance().await,
        ["*.example.test", "*.apps.example.test"]
    );

    let (preparing, confirming) = (Uuid::new_v4(), Uuid::new_v4());
    let revision = prepare(&pool, preparing).await;
    assert_eq!(
        confirm(&pool, revision, preparing).await,
        Err(Refusal::NotIndependent)
    );
    assert_eq!(
        ledger.draft(docs, None).await,
        Err(Refusal::RecoveryUnverified)
    );
    confirm(&pool, revision, confirming).await.unwrap();
    assert!(ledger.draft(docs, None).await.is_ok());
    let taken = hub.child.draft(GIT, Uuid::new_v4());
    assert_eq!(ledger.draft(taken, None).await, Err(Refusal::NameUncertain));
    let original = witnessed(&pool, git.attempt).await;
    assert_eq!(ledger.draft(git, None).await, Ok(original));

    // The confirmed revision binds its attempts. A later interruption needs a fresh revision.
    let later = hub.parent.draft("wiki.apps.example.test", Uuid::new_v4());
    assert_eq!(
        ledger.draft(later, Some(Step::Intent)).await,
        Err(Refusal::Interrupted)
    );
    assert_eq!(
        ledger.draft(media, None).await,
        Err(Refusal::RecoveryUnverified)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_only_the_confirming_session_retires_a_listed_revoked_orphan_without_its_receipt(
    pool: PgPool,
) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    let (preparing, confirming) = (Uuid::new_v4(), Uuid::new_v4());
    let active = hub.parent.draft(MEDIA, Uuid::new_v4());
    assert_eq!(
        ledger.draft(active, Some(Step::Hold)).await,
        Err(Refusal::Interrupted)
    );
    let earlier = prepare(&pool, preparing).await;
    confirm(&pool, earlier, confirming).await.unwrap();
    let orphan = hub.child.draft(GIT, Uuid::new_v4());
    assert_eq!(
        ledger.draft(orphan, Some(Step::Receipt)).await,
        Err(Refusal::Interrupted)
    );
    hub.revoke(&hub.child).await;
    assert_eq!(hub.guidance().await, [json!("*.example.test"), json!(null)]);

    let revision = prepare(&pool, preparing).await;
    confirm(&pool, revision, confirming).await.unwrap();
    let claim = hub.parent.draft(GIT, Uuid::new_v4());
    assert_eq!(ledger.draft(claim, None).await, Err(Refusal::NameUncertain));
    let retirement = |revision, attempt, session, verified| Retirement {
        revision,
        attempt,
        session,
        verified,
    };
    for refused in [
        retirement(revision, orphan.attempt, preparing, true),
        retirement(revision, orphan.attempt, confirming, false),
        retirement(revision, active.attempt, confirming, true),
        retirement(earlier, orphan.attempt, confirming, true),
    ] {
        assert_eq!(retire(&pool, refused).await, Err(Refusal::NotRetirable));
    }
    let orphaned = witnessed(&pool, orphan.attempt).await;
    retire(
        &pool,
        retirement(revision, orphan.attempt, confirming, true),
    )
    .await
    .unwrap();

    let fresh = ledger.draft(claim, None).await.unwrap();
    assert_ne!(fresh, orphaned);
    assert_eq!(receipts(&pool, GIT).await, [fresh]);
    let original = witnessed(&pool, active.attempt).await;
    assert_eq!(ledger.draft(active, None).await, Ok(original));
}
