//! The operator side of the H173 model (see `ledger.rs` for its assumptions and when to delete
//! it): a restore of one store, a recovery revision that an independent operator confirms, and the
//! retirement of a revoked orphan.

use sqlx::PgPool;
use uuid::Uuid;

use super::ledger::{Refusal, UNCERTAIN, active};

/// A store that an operator can restore by itself. The witness is not one.
#[derive(Clone, Copy)]
pub(super) enum Store {
    Receipts,
    Recovery,
}

impl Store {
    const fn table(self) -> &'static str {
        match self {
            Self::Receipts => "h173_receipts.receipts",
            Self::Recovery => "h173_recovery.holds",
        }
    }

    const fn backup(self) -> &'static str {
        match self {
            Self::Receipts => "h173_receipts.backup",
            Self::Recovery => "h173_recovery.backup",
        }
    }
}

/// An operator retires one revoked orphan under a confirmed recovery revision.
pub(super) struct Retirement {
    pub revision: i64,
    pub attempt: Uuid,
    pub operator: Uuid,
    pub verified: bool,
}

/// Takes the backup that a later [`restore`] puts back.
pub(super) async fn back_up(pool: &PgPool, store: Store) {
    sqlx::query(&format!(
        "create table {} as table {}",
        store.backup(),
        store.table()
    ))
    .execute(pool)
    .await
    .unwrap();
}

/// Puts back one store from its backup and leaves the other stores and the witness unchanged.
pub(super) async fn restore(pool: &PgPool, store: Store) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(&format!("delete from {}", store.table()))
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(&format!(
        "insert into {} table {}",
        store.table(),
        store.backup()
    ))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

/// The receipts that name one canonical hostname, sorted by ID.
pub(super) async fn receipts(pool: &PgPool, name: &str) -> Vec<Uuid> {
    sqlx::query_scalar(
        "select id from h173_receipts.receipts where canonical_name = $1 order by id",
    )
    .bind(name)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The receipt ID that the witness recorded for one attempt before either store.
pub(super) async fn witnessed(pool: &PgPool, attempt: Uuid) -> Uuid {
    sqlx::query_scalar("select receipt_id from h173_witness.entries where attempt_id = $1")
        .bind(attempt)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A recovery revision that binds the attempts that are uncertain now.
pub(super) async fn prepare(pool: &PgPool, operator: Uuid) -> i64 {
    sqlx::query_scalar(&format!(
        "insert into h173_witness.recoveries (uncertain, prepared_by)
         select coalesce(array_agg(attempt_id), '{{}}'), $1 from ({UNCERTAIN}) uncertain
         returning revision"
    ))
    .bind(operator)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub(super) async fn confirm(pool: &PgPool, revision: i64, operator: Uuid) -> Result<(), Refusal> {
    let prepared_by: Uuid =
        sqlx::query_scalar("select prepared_by from h173_witness.recoveries where revision = $1")
            .bind(revision)
            .fetch_one(pool)
            .await
            .unwrap();
    if prepared_by == operator {
        return Err(Refusal::NotIndependent);
    }
    sqlx::query("update h173_witness.recoveries set confirmed_by = $2 where revision = $1")
        .bind(revision)
        .bind(operator)
        .execute(pool)
        .await
        .unwrap();
    Ok(())
}

/// Only the confirming operator retires an orphan, after a fresh verification, and only when
/// its requester was revoked. Its receipt is never returned or transferred.
pub(super) async fn retire(pool: &PgPool, retirement: Retirement) -> Result<(), Refusal> {
    let Retirement {
        revision,
        attempt,
        operator,
        verified,
    } = retirement;
    let bound: Option<(Vec<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "select uncertain, confirmed_by from h173_witness.recoveries where revision = $1",
    )
    .bind(revision)
    .fetch_optional(pool)
    .await
    .unwrap();
    let requester: Option<Uuid> = sqlx::query_scalar(
        "select requester_id from h173_witness.entries where attempt_id = $1 and retired_by is null",
    )
    .bind(attempt)
    .fetch_optional(pool)
    .await
    .unwrap();
    let confirmer = bound.as_ref().and_then(|(_, confirmed)| *confirmed);
    let listed = bound.is_some_and(|(uncertain, _)| uncertain.contains(&attempt));
    let Some(requester) = requester.filter(|_| listed && verified && confirmer == Some(operator))
    else {
        return Err(Refusal::NotRetirable);
    };
    if active(pool, requester).await {
        return Err(Refusal::NotRetirable);
    }
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("update h173_witness.entries set retired_by = $2 where attempt_id = $1")
        .bind(attempt)
        .bind(operator)
        .execute(&mut *tx)
        .await
        .unwrap();
    for table in [Store::Recovery.table(), Store::Receipts.table()] {
        sqlx::query(&format!("delete from {table} where attempt_id = $1"))
            .bind(attempt)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    Ok(())
}
