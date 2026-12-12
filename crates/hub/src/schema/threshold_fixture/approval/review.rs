//! Project and sign one current review from the independent Browser session.

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{
    super::{authority, input::canonical_uuid, limits, prepare::DeviceThresholdRequest},
    intent, review_authority, review_snapshot,
    time::{ReviewTime, Stamp},
};
use crate::{
    api_errors::{internal, invalid, pool, schema_dependency},
    config::Config,
    fleet::{
        access::{Authenticated, Identity},
        checks::thresholds::proposal::{Change, Criteria, DeviceThresholdMetric},
        credentials::Vault,
    },
};

#[derive(Default)]
pub struct DeviceThresholdReviewQuery;

#[derive(SimpleObject)]
struct DeviceThresholdReview {
    request: DeviceThresholdRequest,
    metric: Option<DeviceThresholdMetric>,
    previous_threshold_basis_points: Option<i32>,
    proposed_threshold_basis_points: Option<i32>,
    previous_mute_until: Option<DateTime<Utc>>,
    proposed_mute_until: Option<DateTime<Utc>>,
    destination_ids: Vec<ID>,
    approval_intent: Option<String>,
}

#[Object]
impl DeviceThresholdReviewQuery {
    #[graphql(guard = "Authenticated")]
    async fn device_threshold_review(
        &self,
        ctx: &Context<'_>,
        request_id: ID,
    ) -> Result<DeviceThresholdReview> {
        let reviewer = review_authority::reviewer(ctx)?;
        let _permit = limits::projection(ctx)?;
        let id = canonical_uuid(&request_id, "requestId").map_err(|error| invalid(&[error]))?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let scope = review_authority::lock(&mut tx, reviewer, id).await?;
        let now = ReviewTime::sample(ctx)?;
        scope.confirm(now.wall)?;
        let retired = scope
            .request
            .retired_at_restart(&ReviewTime::fingerprint(ctx)?);
        if retired || scope.request.approved_at.is_some() || scope.request.expired_at(now.now()) {
            tx.commit().await.map_err(internal)?;
            scope.confirm(ReviewTime::sample(ctx)?.wall)?;
            let mut terminal = view(scope, None, None, now);
            if retired {
                terminal.request = terminal.request.ineligible();
            }
            return Ok(terminal);
        }
        let snapshot = review_snapshot::capture(&mut tx, &scope, now.wall).await?;
        let current = ReviewTime::sample(ctx)?;
        scope.confirm(current.wall)?;
        let expiry = scope.expires_at.min(scope.request.expires_at);
        let deadline = snapshot
            .deadline(&scope.request.proposal.0.change)?
            .map_or(expiry, |cutoff| cutoff.min(expiry));
        let approval = if current.wall < deadline && !scope.request.expired_at(current.now()) {
            intent::issue(
                schema_dependency::<Vault>(ctx)?,
                &binding(ctx, reviewer, &scope, &snapshot.digest)?,
                (current, deadline),
            )
            .map_err(internal)?
        } else {
            None
        };
        tx.commit().await.map_err(internal)?;
        let checked = ReviewTime::sample(ctx)?;
        scope.confirm(checked.wall)?;
        if checked.wall >= deadline || scope.request.expired_at(checked.now()) {
            return Err(review_snapshot::changed());
        }
        Ok(view(scope, Some(&snapshot), approval, checked))
    }
}

pub(super) fn binding<'a>(
    ctx: &Context<'a>,
    reviewer: &Identity,
    scope: &review_authority::Session,
    snapshot_digest: &'a [u8; 32],
) -> Result<intent::ReviewBinding<'a>> {
    let origin = &schema_dependency::<Config>(ctx)?.public_origin;
    Ok(intent::ReviewBinding {
        origin,
        operator: reviewer.operator().ok_or_else(authority::unavailable)?.id,
        browser_session: reviewer.hosting_requester(),
        request: scope.request.id,
        revision: scope.request.revision,
        proposal_digest: snapshot_digest,
        source_generation: scope.profile.generation,
        boot: ReviewTime::boot(ctx)?,
    })
}

fn view(
    scope: review_authority::Session,
    snapshot: Option<&review_snapshot::Snapshot>,
    approval_intent: Option<String>,
    now: Stamp,
) -> DeviceThresholdReview {
    let current = snapshot.and_then(|snapshot| snapshot.rule.as_ref());
    let requested = &scope.request.proposal.0.change;
    let (metric, criteria, proposed_mute_until) = match requested {
        Change::Create { metric, criteria } => (Some(*metric), Some(criteria), None),
        Change::Update { criteria, .. } => (None, Some(criteria), None),
        Change::Mute { until, .. } => (None, None, Some(*until)),
        Change::ClearMute(_) => (None, None, None),
    };
    let destinations = criteria
        .map(|criteria: &Criteria| criteria.destination_ids.as_slice())
        .or_else(|| current.map(|rule| rule.destination_ids.as_slice()))
        .unwrap_or_default();
    let destination_ids = destinations.iter().map(|id| ID(id.to_string())).collect();
    let proposed_threshold_basis_points = criteria.map(|criteria| criteria.threshold_basis_points);
    DeviceThresholdReview {
        request: DeviceThresholdRequest::of(scope.request, now.now()),
        metric: metric.or_else(|| {
            current.and_then(|rule| DeviceThresholdMetric::from_storage_str(&rule.kind))
        }),
        previous_threshold_basis_points: current.map(|rule| rule.threshold_basis_points),
        proposed_threshold_basis_points,
        previous_mute_until: current.and_then(|rule| rule.mute_until),
        proposed_mute_until,
        destination_ids,
        approval_intent,
    }
}
