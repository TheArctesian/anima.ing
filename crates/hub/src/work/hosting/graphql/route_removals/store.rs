//! Exact requester scope and inert route removal receipts.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::ids::{ApplicationId, DeviceId, OperatorId, RouteId, TokenId};

use super::Intent;

const WINDOW: TimeDelta = TimeDelta::minutes(30);
const RETENTION: TimeDelta = TimeDelta::days(1);
const PENDING_LIMIT: i64 = 50;
const REQUEST_COLUMNS: &str = "r.id, r.revision, r.expires_at, r.route_id, r.expected_name,
    r.application_id, r.device_id, r.proposal_digest, r.approved_digest, r.removed_at";
const ELIGIBLE_ORIGIN: &str = "t.operator_id = r.operator_id and t.scope = 'write'
    and (t.idle_seconds is null or t.last_used_at is not null)
    and (t.kind in ('login', 'command_line') or
         (t.kind = 'api_key' and 'HOSTING_ROUTE_REMOVAL_REQUEST' = any(t.permissions)))";
const EFFECTIVE_EXPIRY: &str =
    "least(t.expires_at, t.last_used_at + t.idle_seconds * interval '1 second')";

#[derive(Clone, Copy)]
pub(super) struct Principal {
    pub(super) operator: OperatorId,
    pub(super) requester: TokenId,
}

#[derive(FromRow)]
pub(super) struct Request {
    pub(super) id: Uuid,
    pub(super) revision: i32,
    pub(super) expires_at: DateTime<Utc>,
    pub(super) route_id: RouteId,
    pub(super) expected_name: String,
    pub(super) application_id: ApplicationId,
    pub(super) device_id: DeviceId,
    pub(super) proposal_digest: Vec<u8>,
    pub(super) approved_digest: Option<Vec<u8>>,
    pub(super) removed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum PrepareError {
    #[error("too many pending route removal requests")]
    Quota,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub(super) async fn prepare(
    db: &PgPool,
    subject: Principal,
    (intent, digest): (&Intent, &[u8]),
    now: DateTime<Utc>,
) -> Result<Request, PrepareError> {
    let mut tx = db.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 1125))")
        .bind(subject.operator.to_string())
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "delete from hosting.route_removal_requests where operator_id = $1 and expires_at <= $2",
    )
    .bind(subject.operator)
    .bind(now - RETENTION)
    .execute(&mut *tx)
    .await?;
    let pending: i64 = sqlx::query_scalar(
        "select count(*) from hosting.route_removal_requests
         where operator_id = $1 and expires_at > $2 and removed_at is null",
    )
    .bind(subject.operator)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    if pending >= PENDING_LIMIT {
        return Err(PrepareError::Quota);
    }
    let row = sqlx::query_as(&format!(
        "insert into hosting.route_removal_requests as r (
            id, operator_id, requester_id, route_id, expected_name, application_id, device_id,
            proposal_digest, revision, created_at, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, 1, $9, $10)
         returning {REQUEST_COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(subject.operator)
    .bind(subject.requester)
    .bind(intent.route)
    .bind(&intent.name)
    .bind(intent.application)
    .bind(intent.device)
    .bind(digest)
    .bind(now)
    .bind(now + WINDOW)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

pub(super) async fn read(
    db: &PgPool,
    (owner, requester): (OperatorId, Option<TokenId>),
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {REQUEST_COLUMNS} from hosting.route_removal_requests r
         join access.api_tokens t on t.id = r.requester_id
         where r.id = $1 and r.operator_id = $2 and ($3::uuid is null or r.requester_id = $3)
           and ({ELIGIBLE_ORIGIN}) and coalesce({EFFECTIVE_EXPIRY} > $4, true)
           and r.expires_at > $5"
    ))
    .bind(id)
    .bind(owner)
    .bind(requester)
    .bind(now)
    .bind(now - RETENTION)
    .fetch_optional(db)
    .await
}

pub(super) async fn lock_review(
    conn: &mut PgConnection,
    owner: OperatorId,
    id: Uuid,
) -> Result<Option<(Request, Option<DateTime<Utc>>)>, sqlx::Error> {
    // Revocation locks the originating token before it cascades into requests.
    let origin: Option<(TokenId, Option<DateTime<Utc>>)> = sqlx::query_as(&format!(
        "select t.id, {EFFECTIVE_EXPIRY} from hosting.route_removal_requests r
         join access.api_tokens t on t.id = r.requester_id
         where r.id = $1 and r.operator_id = $2 and ({ELIGIBLE_ORIGIN}) for share of t"
    ))
    .bind(id)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((requester, expires)) = origin else {
        return Ok(None);
    };
    let request = sqlx::query_as(&format!(
        "select {REQUEST_COLUMNS} from hosting.route_removal_requests r
         where r.id = $1 and r.operator_id = $2 and r.requester_id = $3 for update of r"
    ))
    .bind(id)
    .bind(owner)
    .bind(requester)
    .fetch_optional(conn)
    .await?;
    Ok(request.map(|request| (request, expires)))
}

pub(super) async fn removed(
    conn: &mut PgConnection,
    id: Uuid,
    (reviewer, digest, at): (TokenId, &[u8], DateTime<Utc>),
) -> Result<Request, sqlx::Error> {
    sqlx::query_as(&format!(
        "update hosting.route_removal_requests r
         set removed_at = $2, approved_by = $3, approved_digest = $4
         where r.id = $1 and r.removed_at is null and r.expires_at > $2
         returning {REQUEST_COLUMNS}"
    ))
    .bind(id)
    .bind(at)
    .bind(reviewer)
    .bind(digest)
    .fetch_one(conn)
    .await
}

pub(super) fn retained(request: &Request, now: DateTime<Utc>) -> bool {
    request.expires_at > now - RETENTION
}
