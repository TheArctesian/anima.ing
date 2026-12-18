//! A2ah model tests. The model and its assumptions are in `lab.rs`.
//!
//! Restores of either store, of both, and the administrator's fence. The
//! continuity record notices a restore of one store. Nothing here notices a
//! restore of both stores to a matching past, so a known restore needs a fence.
use super::lab::{
    At, CONFIRM, CONTINUITY, ENABLE, FRESH, OWNER, STAGING, Step, change, fence, inspect, lab,
    propose, reopen, reserve, restore, review, save, verdict,
};
use sqlx::PgPool;
use uuid::Uuid;

const BOTH: &[&str] = &[STAGING, CONTINUITY];

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_restoring_either_store_holds_the_changed_service(pool: PgPool) {
    lab(&pool).await;
    let first = review(&pool, OWNER, 1, 100).await;
    let sibling = review(&pool, OWNER, 2, 100).await;
    save(&pool, BOTH, "early").await;
    let withdrawn = change(&pool, At::new(1, 120), Step::Withdraw(2, 1, first)).await;
    assert_eq!(withdrawn, Ok(Some("true".to_owned())));
    save(&pool, BOTH, "late").await;

    restore(&pool, &[STAGING], "early").await;
    assert!(
        !inspect(&pool, OWNER, (1, first), 130).await,
        "the withdrawal is not revived"
    );
    assert!(inspect(&pool, OWNER, (2, sibling), 130).await);
    restore(&pool, &[STAGING], "late").await;
    assert_eq!(
        verdict(&pool, 1, 131).await,
        "service",
        "a hold stays when the store returns"
    );

    restore(&pool, &[CONTINUITY], "early").await;
    assert_eq!(verdict(&pool, 1, 140).await, "service");
    assert_eq!(verdict(&pool, 2, 140).await, "ready");

    // A lost continuity record names no service, so it holds them all and is never made again.
    sqlx::raw_sql("TRUNCATE continuity_lab.tenant, continuity_lab.services")
        .execute(&pool)
        .await
        .unwrap();
    for slot in [1, 2] {
        assert_eq!(verdict(&pool, slot, 150).await, "tenant");
    }
    assert_eq!(
        reserve(&pool, At::new(2, 150)).await,
        Err("tenant".to_owned())
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM continuity_lab.tenant")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_silent_restore_of_both_stores_is_not_detected(pool: PgPool) {
    lab(&pool).await;
    let intent = propose(&pool, OWNER, 1, 100).await.unwrap();
    save(&pool, BOTH, "past").await;
    let at = At::new(1, 110);
    let first = change(&pool, at, Step::Confirm(OWNER, intent))
        .await
        .unwrap()
        .unwrap();

    restore(&pool, BOTH, "past").await;
    assert_eq!(
        verdict(&pool, 1, 120).await,
        "ready",
        "the matching past passes every check"
    );
    let second = change(&pool, at.at(120), Step::Confirm(OWNER, intent))
        .await
        .unwrap()
        .unwrap();
    assert_ne!(first, second, "one attempt now has two receipts");

    let second: Uuid = second.parse().unwrap();
    save(&pool, BOTH, "confirmed").await;
    let withdrawn = change(&pool, At::new(1, 130), Step::Withdraw(OWNER, 1, second)).await;
    assert_eq!(withdrawn, Ok(Some("true".to_owned())));
    assert!(!inspect(&pool, OWNER, (1, second), 131).await);
    restore(&pool, BOTH, "confirmed").await;
    assert!(
        inspect(&pool, OWNER, (1, second), 140).await,
        "the withdrawn receipt reads again"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_fenced_restore_retires_approvals_and_reopens_without_authority(pool: PgPool) {
    lab(&pool).await;
    let intent = propose(&pool, OWNER, 1, 100).await.unwrap();
    save(&pool, BOTH, "past").await;
    let at = At::new(1, 110);
    let first = change(&pool, at, Step::Confirm(OWNER, intent))
        .await
        .unwrap()
        .unwrap();
    restore(&pool, BOTH, "past").await;

    let fenced = fence(&pool, 200).await;
    assert_eq!(verdict(&pool, 2, 201).await, "tenant");
    assert!(
        !reopen(&pool, OWNER, fenced, 210).await,
        "only the fresh sign-in reopens"
    );
    assert!(!reopen(&pool, FRESH, (fenced.0, Uuid::now_v7()), 210).await);
    assert!(
        !reopen(&pool, FRESH, fenced, 500).await,
        "a reopening lasts five minutes"
    );
    assert!(reopen(&pool, FRESH, fenced, 210).await);
    assert!(
        !reopen(&pool, FRESH, fenced, 211).await,
        "a reopening is used once"
    );

    let retried = change(&pool, at.at(220), Step::Confirm(OWNER, intent)).await;
    assert_eq!(retried, Ok(None), "no earlier proposal survives the fence");
    assert!(!inspect(&pool, OWNER, (1, first.parse().unwrap()), 220).await);
    assert_eq!(propose(&pool, FRESH, 1, 220).await, None);

    change(&pool, At::new(1, 230), Step::Run(CONFIRM))
        .await
        .unwrap();
    assert_eq!(
        propose(&pool, FRESH, 1, 231).await,
        None,
        "no entitlement survives the fence"
    );
    change(&pool, At::new(1, 232), Step::Run(ENABLE))
        .await
        .unwrap();
    let fresh = review(&pool, FRESH, 1, 240).await;
    assert!(inspect(&pool, FRESH, (1, fresh), 242).await);
    assert_eq!(
        propose(&pool, FRESH, 2, 242).await,
        None,
        "each service opts in again"
    );

    // A restore from before the fence carries the earlier epoch, which names no service.
    restore(&pool, &[STAGING], "past").await;
    assert_eq!(verdict(&pool, 2, 250).await, "tenant");
    assert!(!inspect(&pool, FRESH, (1, fresh), 250).await);
}
