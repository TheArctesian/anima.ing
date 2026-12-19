//! A2ah model tests. The model and its assumptions are in `lab.rs`.
//!
//! Restores of either store, of both, and the administrator's fence. The
//! continuity record notices a restore of one store, also inside a
//! reservation, when the restore undoes a new binding, and when it removes a
//! registration. Nothing here notices a restore of both stores to a matching
//! past, so a known restore needs a fence.
use super::lab::{
    At, CONFIRM, CONTINUITY, ENABLE, FRESH, OWNER, REENROL, STAGING, Step, change, commit, fence,
    inspect, lab, propose, reopen, reserve, restore, review, save, settle, verdict,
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
async fn a2ah_a_restore_inside_a_reservation_holds_the_service(pool: PgPool) {
    lab(&pool).await;
    let first = review(&pool, OWNER, 1, 100).await;
    let second = review(&pool, OWNER, 2, 100).await;
    save(&pool, &[STAGING], "unwithdrawn").await;
    for (slot, receipt) in [(1, first), (2, second)] {
        let withdrawn = change(&pool, At::new(slot, 120), Step::Withdraw(OWNER, 1, receipt)).await;
        assert_eq!(withdrawn, Ok(Some("true".to_owned())));
    }
    let settling = At::new(1, 130);
    let resuming = At::new(2, 130);
    let seen = reserve(&pool, settling).await.unwrap();
    reserve(&pool, resuming).await.unwrap();
    restore(&pool, &[STAGING], "unwithdrawn").await;

    let stale = Step::Withdraw(OWNER, 2, first);
    let (refused, landed) = commit(&pool, settling.at(131), &stale, true).await;
    assert_eq!(
        refused.as_deref(),
        Some("false"),
        "a refused change writes nothing"
    );
    assert!(
        !settle(&pool, settling.at(131), seen, landed).await,
        "the store was not at the reserved stamp before the change"
    );
    assert_eq!(
        reserve(&pool, resuming.at(131)).await,
        Err("service".to_owned()),
        "nor for a resume of the exact attempt"
    );
    for (slot, receipt) in [(1, first), (2, second)] {
        assert!(
            !inspect(&pool, OWNER, (slot, receipt), 132).await,
            "the withdrawal does not come back"
        );
        assert_eq!(verdict(&pool, slot, 200).await, "service", "until a fence");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_restore_that_undoes_a_new_binding_holds_the_service(pool: PgPool) {
    lab(&pool).await;
    let receipt = review(&pool, OWNER, 1, 100).await;
    let sibling = review(&pool, OWNER, 2, 100).await;
    save(&pool, &[STAGING], "enrolled").await;
    change(&pool, At::new(1, 110), Step::Run(REENROL))
        .await
        .unwrap();
    assert!(!inspect(&pool, OWNER, (1, receipt), 111).await);

    restore(&pool, &[STAGING], "enrolled").await;
    assert_eq!(
        verdict(&pool, 1, 120).await,
        "service",
        "the record keeps the new binding"
    );
    assert!(
        !inspect(&pool, OWNER, (1, receipt), 120).await,
        "the receipt stays unreadable"
    );
    assert!(inspect(&pool, OWNER, (2, sibling), 120).await);
}

/// A registration in the continuity record. Returns whether the record took the name.
async fn register(pool: &PgPool, sql: &str) -> bool {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_registration_lost_in_a_restore_holds_and_keeps_its_name(pool: PgPool) {
    lab(&pool).await;
    save(&pool, &[STAGING], "unregistered").await;
    sqlx::raw_sql(
        "INSERT INTO staging_lab.service(slot,project,service,repository,account,generation,confirmed,app,name)
         SELECT 3,project,'00000000-0000-0000-0000-000000000027',repository,account,1,true,32,'worker'
         FROM staging_lab.service WHERE slot=2",
    )
    .execute(&pool)
    .await
    .unwrap();
    let first = "SELECT continuity_lab.register(project,service,name,registration,
        staging_lab.service_stamp(slot)) FROM staging_lab.service WHERE slot=3";
    assert!(register(&pool, first).await);
    assert_eq!(verdict(&pool, 3, 110).await, "ready");

    restore(&pool, &[STAGING], "unregistered").await;
    assert_eq!(
        verdict(&pool, 3, 120).await,
        "service",
        "a lost registration holds"
    );
    let again = "SELECT continuity_lab.register(project,gen_random_uuid(),'worker',
        gen_random_uuid(),'\\x') FROM staging_lab.service WHERE slot=1";
    assert!(
        !register(&pool, again).await,
        "the name stays reserved for a new service UUID"
    );
    assert_eq!(verdict(&pool, 2, 120).await, "ready");
    assert_eq!(
        verdict(&pool, 4, 120).await,
        "missing",
        "a name never registered holds nothing"
    );
    let other = "SELECT continuity_lab.register(project,gen_random_uuid(),'batch',
        gen_random_uuid(),'\\x') FROM staging_lab.service WHERE slot=1";
    assert!(register(&pool, other).await, "another name is free");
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
