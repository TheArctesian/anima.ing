//! Request durability for the disposable threshold K1 surface.

use chrono::{DateTime, TimeDelta, Utc};
use ring::digest::{SHA256, digest};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use super::proposal::{Change, Proposal};
use crate::ids::{DeviceId, OperatorId, TokenId};

const PENDING_PER_DEVICE_AND_CREDENTIAL: i64 = 8;
const PENDING_PER_HUB: i64 = 128;
const REQUEST_TTL: TimeDelta = TimeDelta::minutes(15);

#[derive(sqlx::FromRow)]
pub(crate) struct Request {
    pub(crate) id: Uuid,
    pub(crate) device_id: DeviceId,
    pub(crate) source_profile: Uuid,
    preparation_boot: Vec<u8>,
    pub(crate) preparation_until_tick: i64,
    pub(crate) revision: Uuid,
    pub(crate) proposal: Json<Proposal>,
    pub(crate) proposal_digest: Vec<u8>,
    pub(crate) expires_at: DateTime<Utc>,
    pub(crate) approved_at: Option<DateTime<Utc>>,
    pub(crate) approved_intent_digest: Option<Vec<u8>>,
    pub(crate) approved_rule_id: Option<Uuid>,
    pub(crate) approved_rule_revision: Option<Uuid>,
}

impl Request {
    pub(crate) fn expired_at(&self, (wall, elapsed): (DateTime<Utc>, u64)) -> bool {
        wall >= self.expires_at
            || u64::try_from(self.preparation_until_tick)
                .map_or(true, |deadline| elapsed >= deadline)
    }

    pub(crate) fn retired_at_restart(&self, current_boot: &[u8; 32]) -> bool {
        self.approved_at.is_none() && self.preparation_boot.as_slice() != current_boot
    }
}

pub(crate) struct Requester {
    pub(crate) credential: TokenId,
    pub(crate) operator: OperatorId,
    pub(crate) device: DeviceId,
    pub(crate) valid_until: DateTime<Utc>,
    pub(crate) preparation_boot: [u8; 32],
    pub(crate) elapsed_at_admission: u64,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PrepareError {
    #[error("the exact threshold request is unavailable")]
    Unavailable,
    #[error("the request changed or expired")]
    Changed,
    #[error("the proposed mute is outside the admission window")]
    InvalidMute,
    #[error("too many threshold requests are pending")]
    Capacity,
    #[error("threshold preparation could not be stored")]
    Database(#[from] sqlx::Error),
    #[error("threshold preparation could not be checked")]
    InvalidProposal(#[from] serde_json::Error),
}

pub(crate) async fn prepare(
    conn: &mut PgConnection,
    scope: &Requester,
    (proposal, profile): (Proposal, Uuid),
    clock: &dyn crate::clock::Clock,
) -> Result<Request, PrepareError> {
    if scope.device != proposal.device {
        return Err(PrepareError::Unavailable);
    }
    // Exact Hub-wide cap, taken after the caller locked the current credential and profile.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('anima/checks/threshold-prepare/v1', 0))",
    )
    .execute(&mut *conn)
    .await?;
    let now = clock.now();
    if scope.valid_until <= now {
        return Err(PrepareError::Unavailable);
    }
    let encoded = serde_json::to_vec(&("anima/hosting/device-threshold/proposal/v1", &proposal))?;
    let signature = digest(&SHA256, &encoded);
    if let Some(old) = replayable(conn, scope, proposal.caller_request_id).await? {
        if old.device_id != scope.device
            || old.proposal_digest != signature.as_ref()
            || old.source_profile != profile
            || old.retired_at_restart(&scope.preparation_boot)
        {
            return Err(PrepareError::Changed);
        }
        let checked = clock.now();
        if checked < now {
            return Err(PrepareError::Changed);
        }
        return replay(old, scope, checked);
    }
    if at_capacity(conn, scope, now).await? {
        return Err(PrepareError::Capacity);
    }
    let fresh = clock.now();
    if fresh < now || fresh >= scope.valid_until {
        return Err(PrepareError::Unavailable);
    }
    if let Change::Mute { until, .. } = &proposal.change
        && (*until <= fresh || *until > fresh + TimeDelta::hours(24))
    {
        return Err(PrepareError::InvalidMute);
    }
    insert(conn, scope, (proposal, profile, signature.as_ref()), fresh).await
}

async fn at_capacity(
    conn: &mut PgConnection,
    scope: &Requester,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let (all, exact): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE credential_id = $1 AND device_id = $2)
         FROM checks.threshold_fixture_requests
         WHERE approved_at IS NULL AND expires_at > $3 AND preparation_boot = $4 AND preparation_until_tick > $5",
    )
    .bind(scope.credential)
    .bind(scope.device)
    .bind(now)
    .bind(scope.preparation_boot.as_slice())
    .bind(i64::try_from(scope.elapsed_at_admission).unwrap_or(i64::MAX))
    .fetch_one(conn)
    .await?;
    Ok(all >= PENDING_PER_HUB || exact >= PENDING_PER_DEVICE_AND_CREDENTIAL)
}

async fn replayable(
    conn: &mut PgConnection,
    scope: &Requester,
    caller_request: Uuid,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "SELECT
            id, device_id, source_profile, preparation_boot, preparation_until_tick, revision, proposal,
            proposal_digest, expires_at, approved_at, approved_intent_digest, approved_rule_id, approved_rule_revision
         FROM checks.threshold_fixture_requests
         WHERE credential_id = $1 AND operator_id = $2 AND caller_request_id = $3 FOR UPDATE",
    )
    .bind(scope.credential)
    .bind(scope.operator)
    .bind(caller_request)
    .fetch_optional(conn)
    .await
}

fn replay(
    request: Request,
    scope: &Requester,
    now: DateTime<Utc>,
) -> Result<Request, PrepareError> {
    if now >= scope.valid_until {
        return Err(PrepareError::Unavailable);
    }
    if request.approved_at.is_none() && request.expired_at((now, scope.elapsed_at_admission)) {
        return Err(PrepareError::Changed);
    }
    Ok(request)
}

async fn insert(
    conn: &mut PgConnection,
    scope: &Requester,
    (proposal, profile, signature): (Proposal, Uuid, &[u8]),
    now: DateTime<Utc>,
) -> Result<Request, PrepareError> {
    let expiry = (now + REQUEST_TTL).min(scope.valid_until);
    let elapsed =
        i64::try_from(scope.elapsed_at_admission).map_err(|_| PrepareError::Unavailable)?;
    // Anchor to the caller's earlier trusted sample so awaited locks never extend the budget.
    let deadline = elapsed
        .checked_add((expiry - now).num_milliseconds())
        .ok_or(PrepareError::Unavailable)?;
    Ok(sqlx::query_as(
        "INSERT INTO checks.threshold_fixture_requests
            (id, credential_id, operator_id, device_id, caller_request_id, revision, source_profile,
             preparation_boot, preparation_until_tick, proposal, proposal_digest, created_at, expires_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, gen_random_uuid(), $5, $6, $7, $8, $9, $10, $11)
         RETURNING id, device_id, source_profile, preparation_boot, preparation_until_tick, revision, proposal,
             proposal_digest, expires_at, approved_at, approved_intent_digest, approved_rule_id, approved_rule_revision",
    )
    .bind(scope.credential)
    .bind(scope.operator)
    .bind(scope.device)
    .bind(proposal.caller_request_id)
    .bind(profile)
    .bind(scope.preparation_boot.as_slice())
    .bind(deadline)
    .bind(Json(proposal))
    .bind(signature)
    .bind(now)
    .bind(expiry)
    .fetch_one(conn)
    .await?)
}

#[derive(sqlx::FromRow)]
pub(crate) struct OwnedTarget {
    pub(crate) credential: TokenId,
    pub(crate) device: DeviceId,
}

pub(crate) async fn owned_target(
    conn: &mut PgConnection,
    (request, operator): (Uuid, OperatorId),
) -> Result<Option<OwnedTarget>, sqlx::Error> {
    sqlx::query_as(
        "SELECT credential_id AS credential, device_id AS device
         FROM checks.threshold_fixture_requests WHERE id = $1 AND operator_id = $2",
    )
    .bind(request)
    .bind(operator)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn lock_reviewed(
    conn: &mut PgConnection,
    (request, operator): (Uuid, OperatorId),
    target: &OwnedTarget,
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device_id, source_profile, preparation_boot, preparation_until_tick, revision,
                proposal, proposal_digest, expires_at, approved_at, approved_intent_digest, approved_rule_id, approved_rule_revision
         FROM checks.threshold_fixture_requests
         WHERE id = $1 AND operator_id = $2 AND credential_id = $3 AND device_id = $4
         FOR UPDATE",
    )
    .bind(request)
    .bind(operator)
    .bind(target.credential)
    .bind(target.device)
    .fetch_optional(conn)
    .await
}

/// Records the same protected change as a durable receipt. Takes the caller's existing rule lock.
pub(crate) async fn complete(
    conn: &mut PgConnection,
    (request, revision): (Uuid, Uuid),
    (rule, rule_revision): (Uuid, Uuid),
    (now, intent): (DateTime<Utc>, &[u8; 32]),
) -> Result<Option<Request>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE checks.threshold_fixture_requests
         SET approved_at = $3, approved_rule_id = $4, approved_rule_revision = $5,
             approved_intent_digest = $6
         WHERE id = $1 AND revision = $2 AND approved_at IS NULL AND expires_at > $3
         RETURNING id, device_id, source_profile, preparation_boot, preparation_until_tick, revision,
             proposal, proposal_digest, expires_at, approved_at, approved_intent_digest, approved_rule_id, approved_rule_revision",
    )
    .bind(request)
    .bind(revision)
    .bind(now)
    .bind(rule)
    .bind(rule_revision)
    .bind(intent.as_slice())
    .fetch_optional(conn)
    .await
}

pub(crate) async fn origin_target(
    db: &sqlx::PgPool,
    (request, operator, credential): (Uuid, OperatorId, TokenId),
) -> Result<Option<OwnedTarget>, sqlx::Error> {
    sqlx::query_as(
        "SELECT credential_id AS credential, device_id AS device
         FROM checks.threshold_fixture_requests
         WHERE id = $1 AND operator_id = $2 AND credential_id = $3",
    )
    .bind(request)
    .bind(operator)
    .bind(credential)
    .fetch_optional(db)
    .await
}
