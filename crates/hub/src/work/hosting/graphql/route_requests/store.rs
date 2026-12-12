//! Exact owner and receipt storage for the private route request.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::ids::{OperatorId, RouteId, TokenId};

use super::Intent;

const WINDOW: TimeDelta = TimeDelta::minutes(30);
const RETENTION: TimeDelta = TimeDelta::days(1);
const PENDING_LIMIT: i64 = 32;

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
    pub(super) intent: Json<Intent>,
    pub(super) route_id: Option<RouteId>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum PrepareError {
    #[error("too many pending route requests")]
    Quota,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub(super) async fn prepare(
    db: &PgPool,
    who: Principal,
    intent: Intent,
    now: DateTime<Utc>,
) -> Result<Request, PrepareError> {
    let mut tx = db.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 1124))")
        .bind(who.operator.to_string())
        .execute(&mut *tx)
        .await?;
    sqlx::query("delete from hosting.route_requests where operator_id = $1 and expires_at <= $2")
        .bind(who.operator)
        .bind(now - RETENTION)
        .execute(&mut *tx)
        .await?;
    let pending: i64 = sqlx::query_scalar(
        "select count(*) from hosting.route_requests where operator_id = $1 and expires_at > $2 and route_id is null",
    )
    .bind(who.operator)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    if pending >= PENDING_LIMIT {
        return Err(PrepareError::Quota);
    }
    let row = sqlx::query_as(
        "insert into hosting.route_requests (id, operator_id, requester_id, intent, revision, created_at, expires_at)
         values ($1, $2, $3, $4, 1, $5, $6) returning id, revision, expires_at, intent, route_id",
    )
    .bind(Uuid::now_v7())
    .bind(who.operator)
    .bind(who.requester)
    .bind(Json(intent))
    .bind(now)
    .bind(now + WINDOW)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

pub(super) async fn read(
    db: &PgPool,
    owner: OperatorId,
    requester: Option<TokenId>,
    id: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "select id, revision, expires_at, intent, route_id from hosting.route_requests
         where id = $1 and operator_id = $2 and ($3::uuid is null or requester_id = $3)",
    )
    .bind(id)
    .bind(owner)
    .bind(requester)
    .fetch_optional(db)
    .await
}

pub(super) async fn lock_review(
    conn: &mut PgConnection,
    owner: OperatorId,
    id: Uuid,
) -> Result<Option<(Request, Option<DateTime<Utc>>)>, sqlx::Error> {
    let requester: Option<TokenId> = sqlx::query_scalar(
        "select requester_id from hosting.route_requests where id = $1 and operator_id = $2",
    )
    .bind(id)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(requester) = requester else {
        return Ok(None);
    };
    // Revocation locks the credential before cascading through requests.
    let expires: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(
        "select least(expires_at, last_used_at + idle_seconds * interval '1 second')
         from access.api_tokens
         where id = $1 and operator_id = $2 and scope = 'write'
           and (idle_seconds is null or last_used_at is not null)
           and (kind in ('login', 'command_line')
               or (kind = 'api_key' and 'HOSTING_ROUTE_REQUEST' = any(permissions))) for share",
    )
    .bind(requester)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(expires) = expires else {
        return Ok(None);
    };
    let request = sqlx::query_as(
        "select id, revision, expires_at, intent, route_id from hosting.route_requests
         where id = $1 and operator_id = $2 and requester_id = $3 for update",
    )
    .bind(id)
    .bind(owner)
    .bind(requester)
    .fetch_optional(conn)
    .await?;
    Ok(request.map(|request| (request, expires)))
}

pub(super) async fn registered(
    conn: &mut PgConnection,
    id: Uuid,
    (route, browser, now): (RouteId, TokenId, DateTime<Utc>),
) -> Result<Request, sqlx::Error> {
    sqlx::query_as(
        "update hosting.route_requests set route_id = $2, approved_by = $3, approved_at = $4
         where id = $1 and route_id is null and expires_at > $4
         returning id, revision, expires_at, intent, route_id",
    )
    .bind(id)
    .bind(route)
    .bind(browser)
    .bind(now)
    .fetch_one(conn)
    .await
}
