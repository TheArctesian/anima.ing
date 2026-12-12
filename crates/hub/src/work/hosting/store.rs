use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::ids::{DeviceId, JobId, OperatorId, TokenId};

const MAX_PENDING_REQUESTS: i64 = 50;
const EXPIRED_RETENTION: TimeDelta = TimeDelta::days(1);

pub(super) struct Principal {
    pub operator: OperatorId,
    pub requester: TokenId,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CatalogueIntent {
    pub device_id: DeviceId,
    pub device_name: String,
    pub device_revision: DateTime<Utc>,
    pub entry_id: String,
    pub entry_name: String,
    pub entry_version: String,
    pub recipe_revision: String,
    pub needs_open_to_network: bool,
}

#[derive(FromRow)]
pub(super) struct Request {
    pub id: Uuid,
    pub revision: i32,
    pub expires_at: DateTime<Utc>,
    pub intent: Json<CatalogueIntent>,
    pub queued_job_id: Option<JobId>,
    pub application_id: Option<Uuid>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum PrepareError {
    #[error("the operator has too many pending Hosting requests")]
    Quota,
    #[error("the Hosting request could not be stored")]
    Database(#[from] sqlx::Error),
}

pub(super) async fn prepare(
    db: &PgPool,
    principal: Principal,
    intent: CatalogueIntent,
    (now, expires_at): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Request, PrepareError> {
    let mut tx = db.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 1120))")
        .bind(principal.operator.to_string())
        .execute(&mut *tx)
        .await?;
    sqlx::query("delete from hosting.requests where operator_id = $1 and expires_at <= $2")
        .bind(principal.operator)
        .bind(now - EXPIRED_RETENTION)
        .execute(&mut *tx)
        .await?;
    let count: i64 = sqlx::query_scalar(
        "select count(*) from hosting.requests where operator_id = $1 and expires_at > $2",
    )
    .bind(principal.operator)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    if count >= MAX_PENDING_REQUESTS {
        return Err(PrepareError::Quota);
    }

    let id = Uuid::now_v7();
    let mut hash = Sha256::new();
    hash.update(b"anima-hosting-request-v1\0catalogue-install\0");
    hash.update(id.as_bytes());
    hash.update(principal.operator.to_string());
    hash.update(principal.requester.to_string());
    hash.update(intent.device_id.to_string());
    hash.update(intent.device_revision.timestamp_micros().to_be_bytes());
    hash.update(intent.entry_id.as_bytes());
    hash.update(intent.recipe_revision.as_bytes());
    let digest = hash.finalize();

    let request = sqlx::query_as(
        "insert into hosting.requests
            (id, operator_id, requester_id, action, intent, digest, revision, created_at, expires_at)
         values ($1, $2, $3, 'catalogue_install', $4, $5, 1, $6, $7)
         returning id, revision, expires_at, intent, queued_job_id, application_id",
    )
    .bind(id)
    .bind(principal.operator)
    .bind(principal.requester)
    .bind(Json(intent))
    .bind(&digest[..])
    .bind(now)
    .bind(expires_at)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(request)
}

pub(super) async fn request(
    db: &PgPool,
    principal: Principal,
    id: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "select id, revision, expires_at, intent, queued_job_id, application_id from hosting.requests
         where id = $1 and operator_id = $2 and requester_id = $3
           and action = 'catalogue_install'",
    )
    .bind(id)
    .bind(principal.operator)
    .bind(principal.requester)
    .fetch_optional(db)
    .await
}

pub(super) async fn review(
    db: &PgPool,
    operator: OperatorId,
    id: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "select id, revision, expires_at, intent, queued_job_id, application_id from hosting.requests
         where id = $1 and operator_id = $2 and action = 'catalogue_install'",
    )
    .bind(id)
    .bind(operator)
    .fetch_optional(db)
    .await
}

pub(super) async fn lock_review(
    conn: &mut PgConnection,
    operator: OperatorId,
    id: Uuid,
) -> Result<Option<(Request, Option<DateTime<Utc>>)>, sqlx::Error> {
    let requester: Option<TokenId> = sqlx::query_scalar(
        "select requester_id from hosting.requests where id = $1 and operator_id = $2",
    )
    .bind(id)
    .bind(operator)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(requester) = requester else {
        return Ok(None);
    };
    // Token revocation locks the token first, then cascades through requests.
    // An idle-limited session with no recorded use has already idled out.
    let expires: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(
        "select least(t.expires_at, t.last_used_at + t.idle_seconds * interval '1 second')
         from access.api_tokens t
         where t.id = $1 and t.operator_id = $2 and t.scope = 'write'
           and (t.idle_seconds is null or t.last_used_at is not null)
           and (
             (t.kind = 'api_key' and 'HOSTING_REQUEST' = any(t.permissions))
             or t.kind in ('login', 'command_line')
           )
         for share",
    )
    .bind(requester)
    .bind(operator)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(expires) = expires else {
        return Ok(None);
    };

    let request = sqlx::query_as(
        "select id, revision, expires_at, intent, queued_job_id, application_id
         from hosting.requests where id = $1 and operator_id = $2 and requester_id = $3
           and action = 'catalogue_install' for update",
    )
    .bind(id)
    .bind(operator)
    .bind(requester)
    .fetch_optional(conn)
    .await?;
    Ok(request.map(|request| (request, expires)))
}

pub(super) async fn queued(
    conn: &mut PgConnection,
    request: Uuid,
    (reviewer, now): (TokenId, DateTime<Utc>),
    (job, application): (JobId, Uuid),
) -> Result<Request, sqlx::Error> {
    sqlx::query_as(
        "update hosting.requests set queued_job_id = $2, application_id = $3,
          approved_by = $4, approved_at = $5 where id = $1 and queued_job_id is null
         returning id, revision, expires_at, intent, queued_job_id, application_id",
    )
    .bind(request)
    .bind(job)
    .bind(application)
    .bind(reviewer)
    .bind(now)
    .fetch_one(conn)
    .await
}
