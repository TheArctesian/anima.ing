//! A Browser approval commits at most one exact disposable rule change and receipt.

mod apply;
mod intent;
mod review;
mod review_authority;
mod review_snapshot;

pub(super) use review::DeviceThresholdReviewQuery;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use ring::digest::SHA256;
use subtle::ConstantTimeEq as _;

use super::{authority, input::canonical_uuid, limits, prepare::DeviceThresholdRequest};
use crate::{
    api_errors::{internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, Identity},
        checks::thresholds::requests,
        credentials::Vault,
    },
};
use review_snapshot::changed;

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
        let clock = authority::clock(ctx)?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let scope = review_authority::lock(&mut tx, reviewer, request).await?;
        let now = clock.now();
        scope.confirm(now)?;
        if scope.request.revision != revision {
            return Err(changed());
        }
        if let Some(prior) = &scope.request.approved_intent_digest {
            if !bool::from(prior.as_slice().ct_eq(&submitted)) {
                return Err(changed());
            }
            tx.commit().await.map_err(internal)?;
            let checked = clock.now();
            scope.confirm(checked)?;
            if checked < now {
                return Err(changed());
            }
            return Ok(DeviceThresholdRequest::of(scope.request, checked));
        }
        if now >= scope.request.expires_at {
            return Err(changed());
        }
        let snapshot = review_snapshot::capture(&mut tx, &scope, now).await?;
        let expires_at = intent::verify(
            schema_dependency::<Vault>(ctx)?,
            &review::binding(ctx, reviewer, &scope, &snapshot.digest)?,
            &approval_intent,
        )
        .map_err(internal)?
        .ok_or_else(changed)?
        .min(scope.request.expires_at)
        .min(scope.expires_at);

        let confirmed = clock.now();
        require_window(now, confirmed, expires_at)?;
        let applied = apply::change(&mut tx, &scope, &snapshot, confirmed).await?;
        let recorded = clock.now();
        require_window(confirmed, recorded, expires_at)?;
        let receipt = requests::complete(
            &mut tx,
            (request, revision),
            applied,
            (recorded, &submitted),
        )
        .await
        .map_err(internal)?
        .ok_or_else(changed)?;
        require_window(recorded, clock.now(), expires_at)?;
        tx.commit().await.map_err(internal)?;
        Ok(DeviceThresholdRequest::of(receipt, recorded))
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

fn require_window(
    before: DateTime<Utc>,
    now: DateTime<Utc>,
    expires_at: DateTime<Utc>,
) -> Result<()> {
    if now < before || now >= expires_at {
        return Err(changed());
    }
    Ok(())
}
