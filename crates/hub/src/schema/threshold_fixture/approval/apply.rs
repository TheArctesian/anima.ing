//! Apply only the change captured by the locked Browser approval transaction.

use async_graphql::Result;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    review_authority::Session,
    review_snapshot::{Snapshot, changed},
};
use crate::{
    api_errors::internal,
    fleet::{
        checks::thresholds::{
            approved,
            proposal::{Change, DeviceThresholdMetric},
        },
        metrics::{self, ThresholdMetric},
    },
};

pub(super) async fn change(
    conn: &mut PgConnection,
    scope: &Session,
    snapshot: &Snapshot,
    now: DateTime<Utc>,
) -> Result<(Uuid, Uuid)> {
    let target = snapshot.rule.as_ref();
    let device = scope.request.device_id;
    let proposal = &scope.request.proposal.0.change;
    let change = match proposal {
        Change::Create { metric, criteria } => {
            let collection = start(conn, scope, *metric, now).await?;
            approved::create_rule(
                conn,
                (device, metric.as_storage_str(), collection),
                criteria,
            )
            .await
        }
        Change::Update { criteria, .. } => {
            let target = target.ok_or_else(changed)?;
            let generation = if criteria.threshold_basis_points == target.threshold_basis_points {
                None
            } else {
                let metric =
                    DeviceThresholdMetric::from_storage_str(&target.kind).ok_or_else(changed)?;
                Some(start(conn, scope, metric, now).await?)
            };
            approved::change_criteria(conn, target, criteria, (generation, now)).await
        }
        Change::Mute { until, .. } => {
            approved::change_mute(conn, target.ok_or_else(changed)?, (Some(*until), now)).await
        }
        Change::ClearMute(_) => {
            approved::change_mute(conn, target.ok_or_else(changed)?, (None, now)).await
        }
    };
    let saved = change.map_err(internal)?.ok_or_else(changed)?;
    if matches!(proposal, Change::Create { .. } | Change::Update { .. }) {
        approved::pin_destinations(conn, saved.0, &snapshot.destinations)
            .await
            .map_err(internal)?;
    }
    Ok(saved)
}

async fn start(
    conn: &mut PgConnection,
    scope: &Session,
    metric: DeviceThresholdMetric,
    now: DateTime<Utc>,
) -> Result<Uuid> {
    let metric = match metric {
        DeviceThresholdMetric::Cpu => ThresholdMetric::Cpu,
        DeviceThresholdMetric::Memory => ThresholdMetric::Memory,
    };
    metrics::start_collection(conn, metric, &scope.profile, now)
        .await
        .map_err(internal)?
        .ok_or_else(changed)
}
