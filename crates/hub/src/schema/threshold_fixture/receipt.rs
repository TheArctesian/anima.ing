//! Scope historical request reads to the exact originating credential.

use async_graphql::{Context, ID, Object, Result};

use super::{
    ReviewTime, authority, input::canonical_uuid, limits, prepare::DeviceThresholdRequest,
};
use crate::{
    api_errors::{ErrorCode, coded, internal, invalid, pool},
    fleet::{
        access::{Authenticated, Identity, TokenKind},
        checks::thresholds::requests,
    },
};

#[derive(Default)]
pub struct DeviceThresholdReceiptQuery;

#[Object]
impl DeviceThresholdReceiptQuery {
    #[graphql(guard = "Authenticated")]
    async fn device_threshold_change(
        &self,
        ctx: &Context<'_>,
        request_id: ID,
    ) -> Result<DeviceThresholdRequest> {
        if !cfg!(any(test, feature = "test-support")) {
            return Err(authority::unavailable());
        }
        let _permit = limits::projection(ctx)?;
        let identity = ctx
            .data_opt::<Identity>()
            .filter(|identity| {
                matches!(identity.kind(), TokenKind::ApiKey | TokenKind::CommandLine)
            })
            .ok_or_else(|| {
                coded(
                    "Read this request from its original agent or CLI.",
                    ErrorCode::Forbidden,
                )
            })?;
        let credential = identity.hosting_requester();
        let owner = identity.operator().ok_or_else(authority::unavailable)?.id;
        let request =
            canonical_uuid(&request_id, "requestId").map_err(|error| invalid(&[error]))?;
        let clock = authority::clock(ctx)?;
        let pool = pool(ctx)?;
        let found = requests::origin_target(pool, (request, owner, credential))
            .await
            .map_err(internal)?
            .ok_or_else(authority::unavailable)?;
        let mut tx = pool.begin().await.map_err(internal)?;
        let scope = authority::lock(ctx, &mut tx, found.device).await?;
        let receipt = requests::lock_reviewed(&mut tx, (request, owner), &found)
            .await
            .map_err(internal)?
            .filter(|row| row.source_profile == scope.profile.generation)
            .ok_or_else(authority::unavailable)?;
        let expected = clock.now();
        scope.confirm(expected)?;
        tx.commit().await.map_err(internal)?;
        let now = clock.now();
        scope.confirm(now)?;
        if now < expected {
            return Err(authority::unavailable());
        }
        let retired = receipt.retired_at_restart(&ReviewTime::fingerprint(ctx)?);
        let projected = DeviceThresholdRequest::of(receipt, now);
        Ok(if retired {
            projected.ineligible()
        } else {
            projected
        })
    }
}
