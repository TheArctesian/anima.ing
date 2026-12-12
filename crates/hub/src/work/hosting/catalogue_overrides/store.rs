use crate::work::catalogue::overrides::CatalogueOverridePlan;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

use super::plan::{Intent, Planned};
use crate::{
    ids::{JobId, OperatorId, TokenId},
    work::hosting::store::Principal,
};

const MAX_PENDING: i64 = 50;
const EXPIRED_RETENTION: TimeDelta = TimeDelta::days(1);
const LIFETIME: TimeDelta = TimeDelta::minutes(10);

#[derive(FromRow)]
pub(super) struct Request {
    pub id: Uuid,
    pub revision: i32,
    pub expires_at: DateTime<Utc>,
    pub application_id: Uuid,
    pub proposal_digest: Vec<u8>,
    pub intent: Json<Intent>,
    pub projection: Json<CatalogueOverridePlan>,
    pub queued_job_id: Option<JobId>,
    pub approved_by: Option<TokenId>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum PrepareError {
    #[error("This idempotency key already binds a different proposal.")]
    Conflict,
    #[error("The requester credential expired or was revoked.")]
    Requester,
    #[error("The selected machine changed. Read an exact plan again.")]
    DeviceChanged,
    #[error("There are too many pending Catalogue override requests.")]
    Quota,
    #[error("Could not persist the Catalogue override request.")]
    Database(#[from] sqlx::Error),
}

impl Request {
    pub(super) fn replay(self, digest: &[u8; 32]) -> Result<Self, PrepareError> {
        if self.proposal_digest.as_slice() == digest {
            Ok(self)
        } else {
            Err(PrepareError::Conflict)
        }
    }
}

pub(super) async fn by_key<'e>(
    db: impl sqlx::Executor<'e, Database = sqlx::Postgres>,
    principal: &Principal,
    key: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "select id, revision, expires_at, application_id, proposal_digest, intent, projection, queued_job_id, approved_by
         from hosting.catalogue_override_requests
         where operator_id = $1 and requester_id = $2 and idempotency_key = $3",
    ).bind(principal.operator).bind(principal.requester).bind(key).fetch_optional(db).await
}

pub(super) async fn prepare(
    (db, clock): (&PgPool, &dyn crate::clock::Clock),
    principal: &Principal,
    (key, digest): (Uuid, [u8; 32]),
    planned: Planned,
) -> Result<Request, PrepareError> {
    let mut tx = db.begin().await?;
    let Some(expires) = lock_requester(&mut tx, principal.operator, principal.requester).await?
    else {
        return Err(PrepareError::Requester);
    };
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 1127))")
        .bind(principal.operator.to_string())
        .execute(&mut *tx)
        .await?;
    let now = clock.now();
    if expires.is_some_and(|deadline| deadline <= now) {
        return Err(PrepareError::Requester);
    }
    sqlx::query(
        "delete from hosting.catalogue_override_requests
                 where operator_id = $1 and expires_at <= $2",
    )
    .bind(principal.operator)
    .bind(now - EXPIRED_RETENTION)
    .execute(&mut *tx)
    .await?;
    if let Some(existing) = by_key(&mut *tx, principal, key).await? {
        tx.commit().await?;
        return existing.replay(&digest);
    }
    let count: i64 = sqlx::query_scalar(
        "select count(*) from hosting.catalogue_override_requests
         where operator_id = $1 and queued_job_id is null and expires_at > $2",
    )
    .bind(principal.operator)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    if count >= MAX_PENDING {
        return Err(PrepareError::Quota);
    }
    let revision = crate::fleet::devices::lock_hosting_revision(&mut tx, planned.intent.device_id)
        .await
        .map_err(|error| match error {
            crate::fleet::devices::Error::Database(error) => PrepareError::Database(error),
            _ => PrepareError::DeviceChanged,
        })?;
    if revision != planned.intent.device_revision {
        return Err(PrepareError::DeviceChanged);
    }
    let created_at = clock.now();
    if expires.is_some_and(|deadline| deadline <= created_at) {
        return Err(PrepareError::Requester);
    }
    let request = insert(&mut tx, principal, (key, &digest), (planned, created_at)).await?;
    if expires.is_some_and(|deadline| deadline <= clock.now()) {
        return Err(PrepareError::Requester);
    }
    tx.commit().await?;
    Ok(request)
}

async fn insert(
    conn: &mut PgConnection,
    principal: &Principal,
    (key, digest): (Uuid, &[u8; 32]),
    (planned, created_at): (Planned, DateTime<Utc>),
) -> Result<Request, sqlx::Error> {
    sqlx::query_as(
        "insert into hosting.catalogue_override_requests
            (id, operator_id, requester_id, idempotency_key, proposal_digest, application_id,
             device_id, revision, intent, projection, created_at, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7, 1, $8, $9, $10, $11)
         returning id, revision, expires_at, application_id, proposal_digest, intent, projection, queued_job_id, approved_by",
    )
    .bind(Uuid::now_v7())
    .bind(principal.operator)
    .bind(principal.requester)
    .bind(key)
    .bind(&digest[..])
    .bind(Uuid::now_v7())
    .bind(planned.intent.device_id)
    .bind(Json(planned.intent))
    .bind(Json(planned.projection))
    .bind(created_at)
    .bind(created_at + LIFETIME)
    .fetch_one(conn)
    .await
}

pub(super) async fn read(
    db: &PgPool,
    operator: OperatorId,
    requester: Option<TokenId>,
    id: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "select id, revision, expires_at, application_id, proposal_digest, intent, projection, queued_job_id, approved_by
         from hosting.catalogue_override_requests
         where id = $1 and operator_id = $2 and ($3::uuid is null or requester_id = $3)",
    ).bind(id).bind(operator).bind(requester).fetch_optional(db).await
}

pub(super) use review::{Locked, bind_apply, lock, lock_requester};
pub(super) mod checks;
mod review;
