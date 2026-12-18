//! One open rollout at a time (ROL-022, ROL-050): the check and the insert of a start are in one
//! transaction, and the indexes of migration 0940 refuse the second of two starts at once. These
//! tests need PostgreSQL.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{device, version};
use crate::fleet::rollout::store::{self, Begun, Mark, Opening};

/// Starts a rollout of `text` to one machine and commits it when it opened.
async fn start(pool: PgPool, text: &str, automatic: bool, now: DateTime<Utc>) -> Opening {
    let steps = vec![vec![device(1)]];
    let begun = Begun {
        version: version(text),
        automatic,
        first_device: Some(device(1)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let opening = store::begin(&mut tx, begun, now).await.unwrap();
    if let Opening::Opened(_) = opening {
        tx.commit().await.unwrap();
    }
    opening
}

async fn rollouts(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM rollout.rollouts")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_022_a_start_while_a_rollout_is_open_is_refused(pool: PgPool) {
    let now = Utc::now();
    assert!(matches!(
        start(pool.clone(), "0.3.0", false, now).await,
        Opening::Opened(_)
    ));
    assert_eq!(
        start(pool.clone(), "0.3.1", false, now).await,
        Opening::OneInProgress
    );
    assert_eq!(
        start(pool.clone(), "0.3.1", true, now).await,
        Opening::OneInProgress,
        "the automatic start never races a press"
    );
    assert_eq!(rollouts(&pool).await, 1);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_022_of_starts_at_the_same_moment_one_opens_a_rollout(pool: PgPool) {
    let now = Utc::now();
    let starts = (0..4).map(|index| {
        let pool = pool.clone();
        tokio::spawn(async move { start(pool, "0.3.0", index % 2 == 0, now).await })
    });
    let mut opened = 0;
    for started in starts.collect::<Vec<_>>() {
        match started.await.unwrap() {
            Opening::Opened(_) => opened += 1,
            Opening::OneInProgress | Opening::AutomaticDone => {}
        }
    }
    assert_eq!(opened, 1);
    assert_eq!(rollouts(&pool).await, 1);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_050_the_hub_starts_one_automatic_rollout_for_each_version(pool: PgPool) {
    let now = Utc::now();
    let Opening::Opened(first) = start(pool.clone(), "0.3.0", true, now).await else {
        panic!("the first automatic rollout opens");
    };
    let mut conn = pool.acquire().await.unwrap();
    store::mark(&mut conn, first, Mark::Finished, now)
        .await
        .unwrap();
    drop(conn);
    assert_eq!(
        start(pool.clone(), "0.3.0", true, now).await,
        Opening::AutomaticDone
    );
    assert!(
        matches!(
            start(pool.clone(), "0.3.0", false, now).await,
            Opening::Opened(_)
        ),
        "a press may start the same version again"
    );
}
