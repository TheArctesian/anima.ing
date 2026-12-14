//! One request and at most one durable attempt per reviewed route observation.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, types::Json};
use uuid::Uuid;

use super::view::{HostingRouteCheckReceipt, Intent};
use crate::ids::{DeviceId, OperatorId, RouteId, TokenId};

const FIELDS: &str = "id, revision, expires_at, intent, fingerprint, attempt_id, reviewer_id,                       attempt_deadline, terminal_at, receipt";

#[derive(FromRow)]
pub(super) struct Request {
    pub id: Uuid,
    pub revision: i32,
    pub expires_at: DateTime<Utc>,
    pub intent: Json<Intent>,
    pub fingerprint: Vec<u8>,
    pub attempt_id: Option<Uuid>,
    pub reviewer_id: Option<TokenId>,
    pub attempt_deadline: Option<DateTime<Utc>>,
    pub terminal_at: Option<DateTime<Utc>>,
    pub receipt: Option<Json<HostingRouteCheckReceipt>>,
}

#[derive(Clone, Copy)]
pub(super) struct Requester {
    pub operator: OperatorId,
    pub credential: TokenId,
}

#[derive(FromRow)]
pub(super) struct Target {
    pub credential: TokenId,
    pub route: RouteId,
    pub device: DeviceId,
}

pub(super) async fn target(
    conn: &mut PgConnection,
    (operator, id): (OperatorId, Uuid),
) -> Result<Option<Target>, sqlx::Error> {
    sqlx::query_as(
        "select request.requester_id as credential, request.route_id as route,
                (request.intent->>'device')::uuid as device
         from hosting.route_checks request
         where request.operator_id = $1 and request.id = $2",
    )
    .bind(operator)
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// The credential lock precedes the request lock, matching deletion and its cascade.
pub(super) async fn credential(
    conn: &mut PgConnection,
    requester: Requester,
) -> Result<Option<Option<DateTime<Utc>>>, sqlx::Error> {
    sqlx::query_scalar(
        "select least(expires_at, last_used_at + idle_seconds * interval '1 second')
         from access.api_tokens
         where id = $1 and operator_id = $2 and scope = 'write'
           and (idle_seconds is null or last_used_at is not null)
           and (kind in ('login', 'command_line')
               or (kind = 'api_key' and 'HOSTING_ROUTE_REQUEST' = any(permissions)))
         for share",
    )
    .bind(requester.credential)
    .bind(requester.operator)
    .fetch_optional(conn)
    .await
}

/// Reauthorize the exact browser that is reading a review, including hosted idle expiry.
pub(super) async fn reviewing(
    conn: &mut PgConnection,
    (owner, session): (OperatorId, TokenId),
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar(
        "select least(expires_at, last_used_at + idle_seconds * interval '1 second')
         from access.api_tokens
         where id = $1 and operator_id = $2 and kind = 'browser' and scope = 'write'
           and expires_at is not null and (idle_seconds is null or last_used_at is not null)
         for share",
    )
    .bind(session)
    .bind(owner)
    .fetch_optional(conn)
    .await
}

pub(super) async fn read(
    conn: &mut PgConnection,
    who: Requester,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<Request>, sqlx::Error> {
    let sql = format!(
        "select {FIELDS} from hosting.route_checks
         where id = $1 and operator_id = $2 and requester_id = $3
           and coalesce(terminal_at, attempt_deadline, expires_at) > $4 for update",
    );
    sqlx::query_as(&sql)
        .bind(id)
        .bind(who.operator)
        .bind(who.credential)
        .bind(now - TimeDelta::hours(24))
        .fetch_optional(conn)
        .await
}

pub(super) async fn prepare(
    conn: &mut PgConnection,
    who: Requester,
    (intent, digest): (Intent, [u8; 32]),
    now: DateTime<Utc>,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query(
        "delete from hosting.route_checks where operator_id = $1
         and coalesce(terminal_at, attempt_deadline, expires_at) <= $2",
    )
    .bind(who.operator)
    .bind(now - TimeDelta::hours(24))
    .execute(&mut *conn)
    .await?;
    let existing = format!(
        "select {FIELDS} from hosting.route_checks
         where operator_id = $1 and requester_id = $2 and route_id = $3
           and fingerprint = $4 and expires_at > $5 and attempt_id is null",
    );
    if let Some(request) = sqlx::query_as(&existing)
        .bind(who.operator)
        .bind(who.credential)
        .bind(intent.route)
        .bind(&digest[..])
        .bind(now)
        .fetch_optional(&mut *conn)
        .await?
    {
        return Ok(Some(request));
    }
    let insert = format!(
        "insert into hosting.route_checks
          (id, operator_id, requester_id, route_id, intent, fingerprint, created_at, expires_at)
         select $1, $2, $3, $4, $5, $6, $7, $8
         where (select count(*) from hosting.route_checks
                where operator_id = $2 and expires_at > $7 and attempt_id is null) < 32
         returning {FIELDS}",
    );
    sqlx::query_as(&insert)
        .bind(Uuid::now_v7())
        .bind(who.operator)
        .bind(who.credential)
        .bind(intent.route)
        .bind(Json(intent))
        .bind(&digest[..])
        .bind(now)
        .bind(now + TimeDelta::minutes(30))
        .fetch_optional(conn)
        .await
}

pub(super) async fn attempt(
    conn: &mut PgConnection,
    id: Uuid,
    (attempt, reviewer, deadline): (Uuid, TokenId, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    let changed = sqlx::query(
        "update hosting.route_checks set attempt_id = $2, reviewer_id = $3, attempt_deadline = $4
         where id = $1 and attempt_id is null",
    )
    .bind(id)
    .bind(attempt)
    .bind(reviewer)
    .bind(deadline)
    .execute(conn)
    .await?;
    exactly_one(changed.rows_affected())
}

pub(super) async fn finish(
    conn: &mut PgConnection,
    (id, attempt): (Uuid, Uuid),
    now: DateTime<Utc>,
    receipt: Option<HostingRouteCheckReceipt>,
) -> Result<(), sqlx::Error> {
    let changed = sqlx::query(
        "update hosting.route_checks set terminal_at = $3, receipt = $4
         where id = $1 and attempt_id = $2 and attempt_deadline > $3 and terminal_at is null",
    )
    .bind(id)
    .bind(attempt)
    .bind(now)
    .bind(receipt.map(Json))
    .execute(conn)
    .await?;
    exactly_one(changed.rows_affected())
}

fn exactly_one(count: u64) -> Result<(), sqlx::Error> {
    if count == 1 {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}
