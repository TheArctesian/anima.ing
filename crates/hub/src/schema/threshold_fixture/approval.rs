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
        let now = ReviewTime::sample(ctx)?.wall;
        scope.confirm(now)?;
        if scope.request.revision != revision {
            return Err(changed());
        }
        if let Some(prior) = &scope.request.approved_intent_digest {
            if !bool::from(prior.as_slice().ct_eq(&submitted)) {
                return Err(changed());
            }
            tx.commit().await.map_err(internal)?;
            let checked = ReviewTime::sample(ctx)?.wall;
            scope.confirm(checked)?;
            if scope
                .request
                .approved_at
                .is_some_and(|committed| checked < committed)
            {
                return Err(changed());
            }
            return Ok(DeviceThresholdRequest::of(scope.request, checked));
        }
        if now >= scope.request.expires_at {
            return Err(changed());
        }
        let snapshot = review_snapshot::capture(&mut tx, &scope, now).await?;
        let mut window = intent::verify(
            schema_dependency::<Vault>(ctx)?,
            &review::binding(ctx, reviewer, &scope, &snapshot.digest)?,
            &approval_intent,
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

        let confirmed = ReviewTime::sample(ctx)?;
        require_window(confirmed, &window)?;
        let applied = apply::change(&mut tx, &scope, &snapshot, confirmed.wall).await?;
        let recorded = ReviewTime::sample(ctx)?;
        require_window(recorded, &window)?;
        let receipt = requests::complete(
            &mut tx,
            (request, revision),
            applied,
            (recorded.wall, &submitted),
        )
        .await
        .map_err(internal)?
        .ok_or_else(changed)?;
        require_window(ReviewTime::sample(ctx)?, &window)?;
        tx.commit().await.map_err(internal)?;
        Ok(DeviceThresholdRequest::of(receipt, recorded.wall))
    }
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
