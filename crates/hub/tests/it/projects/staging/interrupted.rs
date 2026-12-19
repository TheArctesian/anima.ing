//! A2ah model tests. The model and its assumptions are in `lab.rs`.
//!
//! Interrupted commits to the two stores. While a reservation lasts only
//! its exact attempt may finish it. When it ends unsettled the named service is
//! held, and its siblings stay available.
use super::lab::{
    At, OWNER, Step, change, commit, inspect, lab, propose, reserve, review, settle, verdict,
};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_a_lost_staging_commit_resumes_only_by_its_exact_attempt(pool: PgPool) {
    lab(&pool).await;
    let sibling = review(&pool, OWNER, 2, 100).await;
    let intent = propose(&pool, OWNER, 1, 100).await.unwrap();
    let at = At::new(1, 110);
    reserve(&pool, at).await.unwrap();
    let (lost, _) = commit(&pool, at, &Step::Confirm(OWNER, intent), false).await;
    assert!(lost.is_some(), "the receipt was made but never committed");

    assert_eq!(
        reserve(&pool, At::new(1, 115)).await,
        Err("busy".to_owned())
    );
    assert_eq!(verdict(&pool, 1, 115).await, "busy");
    assert!(inspect(&pool, OWNER, (2, sibling), 115).await);

    let resumed = change(&pool, at.at(120), Step::Confirm(OWNER, intent))
        .await
        .unwrap();
    let receipt: Uuid = resumed.clone().unwrap().parse().unwrap();
    assert!(inspect(&pool, OWNER, (1, receipt), 121).await);
    let retried = change(&pool, at.at(125), Step::Confirm(OWNER, intent))
        .await
        .unwrap();
    assert_eq!(
        retried, resumed,
        "a retry of the same attempt gives the same receipt"
    );
    let other = change(&pool, At::new(1, 130), Step::Confirm(OWNER, intent))
        .await
        .unwrap();
    assert_eq!(other, None, "a used proposal never makes a second receipt");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2ah_an_unsettled_change_holds_only_the_named_service(pool: PgPool) {
    lab(&pool).await;
    let sibling = review(&pool, OWNER, 2, 100).await;
    let intent = propose(&pool, OWNER, 1, 100).await.unwrap();
    let at = At::new(1, 110);
    let seen = reserve(&pool, at).await.unwrap();
    let (first, now) = commit(&pool, at, &Step::Confirm(OWNER, intent), true).await;
    let receipt: Uuid = first.unwrap().parse().unwrap();

    assert!(
        !settle(&pool, at.at(140), seen, now).await,
        "the reservation ended at 140"
    );
    assert_eq!(verdict(&pool, 1, 140).await, "service");
    assert!(!inspect(&pool, OWNER, (1, receipt), 150).await);
    assert_eq!(reserve(&pool, at.at(150)).await, Err("service".to_owned()));
    assert_eq!(
        verdict(&pool, 1, 500).await,
        "service",
        "a hold lasts until a fence"
    );
    assert!(
        inspect(&pool, OWNER, (2, sibling), 150).await,
        "a named hold keeps siblings"
    );

    // A rolled-back commit is indistinguishable from a lost one once the reservation ends.
    let at = At::new(2, 200);
    reserve(&pool, at).await.unwrap();
    commit(&pool, at, &Step::Withdraw(OWNER, 1, sibling), false).await;
    assert_eq!(verdict(&pool, 2, 230).await, "service");
    assert!(!inspect(&pool, OWNER, (2, sibling), 230).await);
}
