//! A2ah model tests. The model and its assumptions are in `lab.rs`.
//!
//! A withdrawal names the exact current receipt and takes effect at once.
//! Nothing revives it, and a re-enable revives no disabled receipt. No receipt
//! moves to a sibling service, another sign-in, a new registration or a new
//! installation binding, and an orphaned registration stays held. An apply
//! holds nothing. A binding change outside a reservation holds the service.
use super::lab::{
    At, DISABLE, ENABLE, FRESH, OWNER, REENROL, REREGISTER, STAGING, Step, change, fence, inspect,
    lab, registration, reopen, restore, review, save, state, verdict,
};
use sqlx::PgPool;
use uuid::Uuid;

/// Login, linked CLI, agent key, cross-origin, agent browser, other operator, signed out.
const NOT_ALLOWED: [i32; 7] = [3, 4, 5, 6, 7, 8, 9];

async fn withdraw(pool: &PgPool, who: i32, (revision, receipt): (i32, Uuid), tick: i32) -> String {
    let answer = change(
        pool,
        At::new(1, tick),
        Step::Withdraw(who, revision, receipt),
    )
    .await;
    answer.unwrap().unwrap()
}

/// A Jobs write to the installation of slot 1, outside any reservation.
async fn jobs(pool: &PgPool, change: &str) {
    let sql = format!("UPDATE staging_lab.installation SET {change} WHERE app=31");
    sqlx::raw_sql(&sql).execute(pool).await.unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_withdrawal_binds_the_current_revision(pool: PgPool) {
    lab(&pool).await;
    let older = review(&pool, OWNER, 1, 100).await;
    let head = review(&pool, OWNER, 1, 110).await;
    let sibling = review(&pool, OWNER, 2, 110).await;
    for stale in [(1, older), (1, head), (2, older)] {
        assert_eq!(withdraw(&pool, OWNER, stale, 120).await, "false");
    }
    for who in NOT_ALLOWED {
        assert_eq!(withdraw(&pool, who, (2, head), 120).await, "false");
    }
    assert!(inspect(&pool, OWNER, (1, head), 121).await);

    assert_eq!(
        withdraw(&pool, 2, (2, head), 122).await,
        "true",
        "another current browser"
    );
    assert!(
        !inspect(&pool, OWNER, (1, head), 122).await,
        "a withdrawal applies at once"
    );
    assert_eq!(
        withdraw(&pool, OWNER, (2, head), 123).await,
        "true",
        "a retry answers the same"
    );
    let tombstones: i64 = sqlx::query_scalar("SELECT count(*) FROM staging_lab.withdrawn")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(tombstones, 1);
    assert!(inspect(&pool, OWNER, (2, sibling), 123).await);

    let newer = review(&pool, OWNER, 1, 140).await;
    assert!(inspect(&pool, OWNER, (1, newer), 142).await);
    change(&pool, At::new(1, 143), Step::Run(DISABLE))
        .await
        .unwrap();
    assert!(
        !inspect(&pool, OWNER, (1, newer), 144).await,
        "a disable applies at once"
    );
    change(&pool, At::new(1, 145), Step::Run(ENABLE))
        .await
        .unwrap();
    assert!(
        !inspect(&pool, OWNER, (1, newer), 146).await,
        "a re-enable revives no receipt"
    );
    let newest = review(&pool, OWNER, 1, 150).await;
    assert!(
        inspect(&pool, OWNER, (1, newest), 152).await,
        "only a new review gives access"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_an_apply_holds_nothing_and_a_new_binding_needs_a_new_review(pool: PgPool) {
    lab(&pool).await;
    let receipt = review(&pool, OWNER, 1, 100).await;
    jobs(&pool, "history_ordinal=history_ordinal+1").await;
    assert_eq!(
        verdict(&pool, 1, 110).await,
        "ready",
        "an apply holds nothing"
    );
    assert!(inspect(&pool, OWNER, (1, receipt), 110).await);

    change(&pool, At::new(1, 120), Step::Run(REENROL))
        .await
        .unwrap();
    assert_eq!(
        verdict(&pool, 1, 121).await,
        "ready",
        "a settled re-enrollment"
    );
    assert!(
        !inspect(&pool, OWNER, (1, receipt), 121).await,
        "the review target binds the installation"
    );
    let fresh = review(&pool, OWNER, 1, 130).await;
    assert!(inspect(&pool, OWNER, (1, fresh), 132).await);
    jobs(&pool, "enrollment=enrollment+1").await;
    assert_eq!(
        verdict(&pool, 1, 140).await,
        "service",
        "a binding change outside a reservation holds"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_receipts_never_move_and_orphans_stay_held(pool: PgPool) {
    lab(&pool).await;
    let receipt = review(&pool, OWNER, 1, 100).await;
    let sibling = review(&pool, OWNER, 2, 100).await;
    assert!(
        !inspect(&pool, OWNER, (2, receipt), 110).await,
        "not through a sibling service"
    );
    assert!(
        !inspect(&pool, 2, (1, receipt), 110).await,
        "not from another sign-in"
    );
    assert!(
        !inspect(&pool, 8, (1, receipt), 110).await,
        "not for another operator"
    );

    let old = registration(&pool, 1).await;
    save(&pool, &[STAGING], "registered").await;
    change(&pool, At::new(1, 120), Step::Run(REREGISTER))
        .await
        .unwrap();
    let new = registration(&pool, 1).await;
    assert!(
        !inspect(&pool, OWNER, (1, receipt), 121).await,
        "not to a new registration"
    );
    assert_eq!(state(&pool, old).await.as_deref(), Some("retired"));

    restore(&pool, &[STAGING], "registered").await;
    assert_eq!(verdict(&pool, 1, 130).await, "service");
    assert!(inspect(&pool, OWNER, (2, sibling), 130).await);
    let fenced = fence(&pool, 200).await;
    assert!(reopen(&pool, FRESH, fenced, 210).await);
    assert_eq!(
        state(&pool, old).await.as_deref(),
        Some("retired"),
        "never ready again"
    );
    assert_eq!(
        state(&pool, new).await.as_deref(),
        Some("hold"),
        "an orphan stays held"
    );
    assert_eq!(verdict(&pool, 1, 211).await, "service");
    assert_eq!(verdict(&pool, 2, 211).await, "ready");
}
