//! The private PostgreSQL lease rows, edited inside the caller's transaction.

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgTransactionManager;
use sqlx::types::Json;
use sqlx::{PgConnection, PgExecutor, TransactionManager};
use uuid::Uuid;

use super::enrollment::EnrolledRequest;
use super::phone::Phone;
use super::requests::RecordedRequest;
use super::{Caller, Error, Holder, Lease, LeaseBook, LeaseScope, Policy, Stage, View};
use crate::ids::{OperatorId, TokenId};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Snapshot {
    maximum_age_millis: i64,
    leases: Vec<Lease>,
    requests: Vec<(TokenId, RecordedRequest)>,
    phones: Vec<Phone>,
    #[serde(default)]
    enrollments: Vec<EnrolledRequest>,
}

impl Snapshot {
    fn of(book: &LeaseBook) -> Self {
        let mut leases: Vec<_> = book.leases.values().cloned().collect();
        leases.sort_unstable_by_key(|row| row.scope.lease);
        let mut requests: Vec<_> = book
            .requests
            .iter()
            .map(|((_, token, _), request)| (*token, request.clone()))
            .collect();
        requests.sort_unstable_by_key(|(token, request)| {
            (Uuid::from(*token), request.input.request_id)
        });
        let mut phones: Vec<_> = book.phones.values().copied().collect();
        phones.sort_unstable_by_key(|phone| phone.enrolled.reference);
        let mut enrollments: Vec<_> = book.enrollments.values().copied().collect();
        enrollments.sort_unstable_by_key(|row| row.request.id);
        Self {
            maximum_age_millis: book.policy.maximum_age().num_milliseconds(),
            leases,
            requests,
            phones,
            enrollments,
        }
    }

    fn book(&self, account: OperatorId) -> Result<LeaseBook, sqlx::Error> {
        if self
            .leases
            .iter()
            .any(|lease| lease.holder.account != account)
        {
            return Err(sqlx::Error::Protocol(
                "device leases belong to a different account".into(),
            ));
        }
        let policy = policy(self.maximum_age_millis)
            .ok_or_else(|| sqlx::Error::Protocol("invalid stored device lease policy".into()))?;
        Ok(LeaseBook {
            policy,
            leases: self
                .leases
                .iter()
                .map(|lease| (lease.scope.lease, lease.clone()))
                .collect(),
            requests: self
                .requests
                .iter()
                .map(|(token, request)| {
                    ((account, *token, request.input.request_id), request.clone())
                })
                .collect(),
            phones: self
                .phones
                .iter()
                .map(|phone| ((account, phone.enrolled.reference), *phone))
                .collect(),
            enrollments: self
                .enrollments
                .iter()
                .map(|row| ((account, row.request.id), *row))
                .collect(),
            audit: Vec::new(),
        })
    }
}

fn policy(milliseconds: i64) -> Option<Policy> {
    TimeDelta::try_milliseconds(milliseconds).and_then(|time| Policy::new(time).ok())
}

/// Lock the owning account before touching a job row. Do not hold this lock outside a
/// transaction: renew, expiry, claim and release must commit their effects together.
///
/// # Errors
/// Returns a SQL error when the lock cannot be taken or the connection is outside a transaction.
pub async fn lock_in(conn: &mut PgConnection, account: OperatorId) -> Result<(), sqlx::Error> {
    if PgTransactionManager::get_transaction_depth(conn) == 0 {
        return Err(sqlx::Error::Protocol(
            "device lease edits require a transaction".into(),
        ));
    }
    sqlx::query(
        "INSERT INTO devices.device_lease_books (account_id) VALUES ($1) ON CONFLICT DO NOTHING",
    )
    .bind(account)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "SELECT account_id FROM devices.device_lease_books WHERE account_id = $1 FOR UPDATE",
    )
    .bind(account)
    .fetch_one(&mut *conn)
    .await?;
    Ok(())
}

/// Read the exact ready generation under a shared lock until the caller commits.
///
/// # Errors
/// Returns a SQL error outside a transaction or for unreadable state, or an inner denial
/// for an unavailable or expired lease.
pub(crate) async fn ready_in(
    conn: &mut PgConnection,
    caller: &Caller,
    scope: LeaseScope,
    now: impl FnOnce() -> DateTime<Utc>,
) -> Result<Result<(Holder, View), Error>, sqlx::Error> {
    if PgTransactionManager::get_transaction_depth(conn) == 0 {
        return Err(sqlx::Error::Protocol(
            "device authority requires a transaction".into(),
        ));
    }
    let locked = sqlx::query_as::<_, (i64, Json<Lease>)>(
        "WITH book AS MATERIALIZED (
            SELECT state FROM devices.device_lease_books WHERE account_id = $1 FOR SHARE
         )
         SELECT (state->>'maximum_age_millis')::bigint, lease
         FROM book, jsonb_array_elements(state->'leases') AS lease
         WHERE lease->'scope'->>'lease' = $2::uuid::text",
    )
    .bind(caller.holder().account)
    .bind(scope.lease)
    .fetch_optional(conn)
    .await?;
    Ok(locked.map_or(Err(Error::NotFound), |(age, Json(lease))| {
        if lease.scope != scope || !caller.sees(&lease.holder, true) {
            return Err(Error::NotFound);
        }
        let view = lease.view(policy(age).ok_or(Error::Conflict)?);
        if view.stage != Stage::Ready || view.ends_at.is_none_or(|end| now() >= end) {
            return Err(Error::Conflict);
        }
        Ok((lease.holder, view))
    }))
}

/// The inner result is the domain answer. A refusal can record a lapse, so the caller
/// commits a successful SQL result even when the domain answer is a refusal.
///
/// # Errors
/// Returns a SQL error if locking, loading, or saving fails. The inner result reports the domain
/// action.
pub async fn edit_in<R>(
    conn: &mut PgConnection,
    account: OperatorId,
    edit: impl FnOnce(&mut LeaseBook) -> Result<R, Error>,
) -> Result<Result<R, Error>, sqlx::Error> {
    lock_in(conn, account).await?;
    let stored = sqlx::query_scalar::<_, Option<Json<Snapshot>>>(
        "SELECT state FROM devices.device_lease_books WHERE account_id = $1",
    )
    .bind(account)
    .fetch_one(&mut *conn)
    .await?;
    let mut book = stored.as_ref().map_or_else(
        || Ok(LeaseBook::default()),
        |snapshot| snapshot.0.book(account),
    )?;
    let answer = edit(&mut book);
    save(
        conn,
        account,
        book,
        stored.as_ref().map(|snapshot| &snapshot.0),
    )
    .await?;
    Ok(answer)
}

async fn save(
    conn: &mut PgConnection,
    account: OperatorId,
    book: LeaseBook,
    previous: Option<&Snapshot>,
) -> Result<(), sqlx::Error> {
    if book
        .leases
        .values()
        .any(|row| row.holder.account != account)
        || book.requests.keys().any(|(owner, _, _)| *owner != account)
        || book.phones.keys().any(|(owner, _)| *owner != account)
        || book.enrollments.keys().any(|(owner, _)| *owner != account)
        || book.audit.iter().any(|row| row.holder.account != account)
    {
        return Err(sqlx::Error::Protocol(
            "device lease edit crossed an account boundary".into(),
        ));
    }
    let state = Snapshot::of(&book);
    if previous != Some(&state) {
        let (sweep_at, reclaim_pending) = book.sweep_work();
        sqlx::query("UPDATE devices.device_lease_books SET state = $2, sweep_at = $3, reclaim_pending = $4 WHERE account_id = $1")
            .bind(account).bind(Json(state)).bind(sweep_at).bind(reclaim_pending).execute(&mut *conn).await?;
    }
    for receipt in book.audit {
        sqlx::query("INSERT INTO devices.device_lease_audit (account_id, lease_id, at, event) VALUES ($1, $2, $3, $4)")
            .bind(account).bind(receipt.scope.lease).bind(receipt.at).bind(Json(receipt)).execute(&mut *conn).await?;
    }
    Ok(())
}

/// Accounts with an expired lease or with reclaim work not yet held by a worker.
///
/// # Errors
/// Returns an error if due accounts cannot be read.
pub async fn due<'e>(
    executor: impl PgExecutor<'e>,
    now: DateTime<Utc>,
) -> Result<Vec<OperatorId>, sqlx::Error> {
    sqlx::query_scalar("SELECT account_id FROM devices.device_lease_books WHERE sweep_at <= $1 OR reclaim_pending ORDER BY account_id")
        .bind(now).fetch_all(executor).await
}

#[cfg(test)]
mod database_tests;
