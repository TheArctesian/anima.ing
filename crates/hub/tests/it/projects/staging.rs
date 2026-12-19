//! A2u. Each issuer connection sees a shared synthetic recovery witness through
//! a temporary view. Only the other fixture tables participate in restore tests.
//! A separate owner connection changes the source.
//! This does not model a durable external witness or browser transport.
mod interrupted;
mod lab;
mod restores;
mod withdrawal;

use sqlx::{Acquire as _, PgConnection, PgPool, Postgres, Transaction, pool::PoolConnection};
use std::time::Duration;
use uuid::Uuid;

async fn fixture(pool: &PgPool) -> PoolConnection<Postgres> {
    let mut db = pool.acquire().await.unwrap();
    for script in [
        include_str!("../../fixtures/staging_source.sql"),
        include_str!("../../fixtures/staging_confirmation.sql"),
        include_str!("../../fixtures/staging_recovery.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *db).await.unwrap();
    }
    db
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2u_staging_confirmation_and_recovery(pool: PgPool) {
    let mut db = fixture(&pool).await;
    sqlx::raw_sql(include_str!("../../fixtures/staging_cases.sql"))
        .execute(&mut *db)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2u_staging_registration_and_recovery_epochs(pool: PgPool) {
    let mut db = fixture(&pool).await;
    sqlx::raw_sql(include_str!("../../fixtures/staging_registration.sql"))
        .execute(&mut *db)
        .await
        .unwrap();
}

async fn preview(db: &mut PgConnection) -> Uuid {
    sqlx::query_scalar("SELECT pg_temp.review(1,1,30)")
        .fetch_one(db)
        .await
        .unwrap()
}

async fn issue(db: &mut PgConnection, intent: Uuid) -> Option<Uuid> {
    sqlx::query_scalar("SELECT pg_temp.issue(1,$1,gen_random_uuid(),31)")
        .bind(intent)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn finish_after_wait(mut tx: Transaction<'_, Postgres>, other: i32, commit: bool) {
    // Observe the other session blocked by this exact transaction, independent of scheduling.
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let waiting: bool =
                sqlx::query_scalar("SELECT pg_backend_pid()=ANY(pg_blocking_pids($1))")
                    .bind(other)
                    .fetch_one(&mut *tx)
                    .await
                    .unwrap();
            if waiting {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("source changes and review issuance must serialize");
    if commit {
        tx.commit().await.unwrap();
    } else {
        tx.rollback().await.unwrap();
    }
}

const DETACH: &str = "UPDATE projects.repositories SET account_id=NULL";
const RECONNECT: &str =
    "UPDATE projects.repositories SET account_id='00000000-0000-0000-0000-0000000000aa'";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2u_source_update_first_rechecks_the_committed_association(pool: PgPool) {
    let mut issuer = fixture(&pool).await;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *issuer)
        .await
        .unwrap();
    for commit in [true, false] {
        let intent = preview(&mut issuer).await;
        let mut owner = pool.begin().await.unwrap();
        for sql in [DETACH, RECONNECT] {
            sqlx::query(sql).execute(&mut *owner).await.unwrap();
        }
        let (receipt, ()) = tokio::join!(
            issue(&mut issuer, intent),
            finish_after_wait(owner, pid, commit)
        );
        assert_eq!(receipt.is_some(), !commit);
    }
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM staging_lab.reviews")
        .fetch_one(&mut *issuer)
        .await
        .unwrap();
    assert_eq!(total, 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2u_issuer_first_preserves_receipt_but_rechecks_inspection(pool: PgPool) {
    let mut issuer = fixture(&pool).await;
    let mut owner = pool.acquire().await.unwrap();
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *owner)
        .await
        .unwrap();
    let intent = preview(&mut issuer).await;
    let mut tx = issuer.begin().await.unwrap();
    let receipt = issue(&mut tx, intent).await.unwrap();
    let (updated, ()) = tokio::join!(
        sqlx::query(DETACH).execute(&mut *owner),
        finish_after_wait(tx, pid, true)
    );
    assert_eq!(updated.unwrap().rows_affected(), 1);
    sqlx::query(RECONNECT).execute(&mut *owner).await.unwrap();
    let observed: (i64, bool) = sqlx::query_as(
        "SELECT count(*),pg_temp.inspect(1,$1,32) FROM staging_lab.reviews WHERE review=$1",
    )
    .bind(receipt)
    .fetch_one(&mut *issuer)
    .await
    .unwrap();
    assert_eq!(observed, (1, false));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2h_known_restores_retire_staging_reviews_and_require_current_sources(pool: PgPool) {
    let mut db = fixture(&pool).await;
    for script in [
        include_str!("../../fixtures/staging_fence.sql"),
        include_str!("../../fixtures/staging_restore.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *db).await.unwrap();
    }
}
