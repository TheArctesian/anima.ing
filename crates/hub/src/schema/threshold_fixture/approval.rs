//! A Browser approval commits at most one exact disposable rule change and receipt.

mod apply;
mod intent;
mod review;
mod review_authority;
mod review_snapshot;
mod time;

pub(super) use review::DeviceThresholdReviewQuery;
pub(in crate::schema) use time::ReviewTime;

use async_graphql::{Context, ID, Object, Result};
use ring::digest::SHA256;
use sqlx::PgConnection;
use subtle::ConstantTimeEq as _;

use super::{input::canonical_uuid, limits, prepare::DeviceThresholdRequest};
use crate::{
    api_errors::{internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, Identity},
        checks::thresholds::requests,
        credentials::Vault,
    },
};
use review_snapshot::changed;
use time::Stamp;

#[derive(Default)]
pub struct DeviceThresholdApprovalMutation;

#[Object]
impl DeviceThresholdApprovalMutation {
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the reviewed GraphQL root exposes three independent fields"
    )]
    async fn approve_device_threshold_change(
        &self,
        ctx: &Context<'_>,
        request_id: ID,
        expected_revision: ID,
        approval_intent: String,
    ) -> Result<DeviceThresholdRequest> {
        let reviewer = review_authority::reviewer(ctx)?;
        let _permit = limits::projection(ctx)?;
        let request =
            canonical_uuid(&request_id, "requestId").map_err(|error| invalid(&[error]))?;
        let revision = canonical_uuid(&expected_revision, "expectedRevision")
            .map_err(|error| invalid(&[error]))?;
        let submitted = submitted_digest(reviewer, &approval_intent).ok_or_else(changed)?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let scope = review_authority::lock(&mut tx, reviewer, request).await?;
        let now = ReviewTime::sample(ctx)?;
        scope.confirm(now.wall)?;
        if scope.request.revision != revision {
            return Err(changed());
        }
        if let Some(prior) = &scope.request.approved_intent_digest {
            if !bool::from(prior.as_slice().ct_eq(&submitted)) {
                return Err(changed());
            }
            tx.commit().await.map_err(internal)?;
            let checked = ReviewTime::sample(ctx)?;
            scope.confirm(checked.wall)?;
            if scope
                .request
                .approved_at
                .is_some_and(|committed| checked.wall < committed)
            {
                return Err(changed());
            }
            return Ok(DeviceThresholdRequest::of(scope.request, checked.now()));
        }
        if scope.request.expired_at(now.now())
            || scope
                .request
                .retired_at_restart(&ReviewTime::fingerprint(ctx)?)
        {
            return Err(changed());
        }
        let receipt = apply_review(
            ctx,
            (&mut tx, &scope),
            (reviewer, &approval_intent, &submitted),
            now.wall,
        )
        .await?;
        tx.commit().await.map_err(internal)?;
        Ok(DeviceThresholdRequest::of(receipt, now.now()))
    }
}

async fn apply_review(
    ctx: &Context<'_>,
    (conn, scope): (&mut PgConnection, &review_authority::Session),
    (reviewer, submitted_intent, submitted): (&Identity, &str, &[u8; 32]),
    now: chrono::DateTime<chrono::Utc>,
) -> Result<requests::Request> {
    let snapshot = review_snapshot::capture(conn, scope, now).await?;
    let mut window = intent::verify(
        schema_dependency::<Vault>(ctx)?,
        &review::binding(ctx, reviewer, scope, &snapshot.digest)?,
        submitted_intent,
    )
    .map_err(internal)?
    .ok_or_else(changed)?;
    window.ends_at = window
        .ends_at
        .min(scope.request.expires_at)
        .min(scope.expires_at);
    if let Some(cutoff) = snapshot.deadline(&scope.request.proposal.0.change)? {
        window.ends_at = window.ends_at.min(cutoff);
    }

    let request_tick =
        u64::try_from(scope.request.preparation_until_tick).map_err(|_| changed())?;
    window.deadline_millis = window.deadline_millis.min(request_tick);
    let confirmed = ReviewTime::sample(ctx)?;
    require_window(confirmed, &window)?;
    let applied = apply::change(conn, scope, &snapshot, confirmed.wall).await?;
    let recorded = ReviewTime::sample(ctx)?;
    require_window(recorded, &window)?;
    let receipt = requests::complete(
        conn,
        (scope.request.id, scope.request.revision),
        applied,
        (recorded.wall, submitted),
    )
    .await
    .map_err(internal)?
    .ok_or_else(changed)?;
    require_window(ReviewTime::sample(ctx)?, &window)?;
    Ok(receipt)
}

fn submitted_digest(reviewer: &Identity, intent: &str) -> Option<[u8; 32]> {
    if !intent::is_canonical_wire(intent) {
        return None;
    }
    let mut hash = ring::digest::Context::new(&SHA256);
    hash.update(b"anima/hosting/device-threshold/consumed-review/v1");
    hash.update(reviewer.hosting_requester().to_string().as_bytes());
    hash.update(intent.as_bytes());
    let value = hash.finish();
    value.as_ref().try_into().ok()
}

fn require_window(now: Stamp, window: &intent::Window) -> Result<()> {
    if now.wall < window.starts_at
        || now.wall >= window.ends_at
        || now.elapsed_millis >= window.deadline_millis
    {
        return Err(changed());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};

    use super::{Stamp, intent::Window, require_window};

    #[test]
    fn threshold_approval_elapsed_deadline_expires_without_a_wall_change() {
        let wall = DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(1);
        let window = Window {
            starts_at: wall,
            ends_at: wall + TimeDelta::minutes(2),
            deadline_millis: 100,
        };
        assert!(
            require_window(
                Stamp {
                    wall,
                    elapsed_millis: 99
                },
                &window
            )
            .is_ok()
        );
        assert!(
            require_window(
                Stamp {
                    wall,
                    elapsed_millis: 100
                },
                &window
            )
            .is_err()
        );
    }
}
