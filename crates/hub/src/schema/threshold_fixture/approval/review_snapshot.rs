//! Resolve exactly the rule revision and fixture destinations covered by the review.

use async_graphql::Result;
use chrono::{DateTime, Utc};
use ring::digest::{SHA256, digest};
use sqlx::PgConnection;

use super::{super::authority, review_authority::Session};
use crate::{
    api_errors::{ErrorCode, coded, internal},
    fleet::{
        checks::thresholds::{
            approved::{ReviewRule, lock_rule_for_change, unused_metric},
            proposal::{Change, DeviceThresholdMetric},
        },
        metrics::source_uses_fixture_profile,
        notifications::{FixtureDestination, lock_reviewed_destinations},
    },
};

pub(super) struct Snapshot {
    pub(super) rule: Option<ReviewRule>,
    pub(super) digest: [u8; 32],
    pub(super) destinations: Vec<FixtureDestination>,
}

impl Snapshot {
    pub(super) fn deadline(&self, proposal: &Change) -> Result<Option<DateTime<Utc>>> {
        match proposal {
            Change::Mute { until, .. } => Ok(Some(*until)),
            Change::ClearMute(_) => self
                .rule
                .as_ref()
                .and_then(|rule| rule.mute_until)
                .map(Some)
                .ok_or_else(changed),
            _ => Ok(None),
        }
    }
}

pub(super) async fn capture(
    conn: &mut PgConnection,
    scope: &Session,
    now: DateTime<Utc>,
) -> Result<Snapshot> {
    let proposal = &scope.request.proposal.0.change;
    let device = scope.request.device_id;
    let (rule, desired) = match proposal {
        Change::Create { metric, criteria } => {
            if !unused_metric(conn, (device, metric.as_storage_str()))
                .await
                .map_err(internal)?
            {
                return Err(changed());
            }
            (None, criteria.destination_ids.as_slice())
        }
        Change::Mute { rule, .. } | Change::ClearMute(rule) | Change::Update { rule, .. } => {
            let current = lock_rule_for_change(conn, device, rule)
                .await
                .map_err(internal)?
                .ok_or_else(changed)?;
            if !source_uses_fixture_profile(conn, &scope.profile, current.source_generation)
                .await
                .map_err(internal)?
            {
                return Err(authority::unavailable());
            }
            if current
                .collected_at
                .is_some_and(|watermark| watermark > now)
            {
                return Err(changed());
            }
            let desired = match proposal {
                Change::Update { criteria, .. } => criteria.destination_ids.as_slice(),
                _ => &[],
            };
            (Some(current), desired)
        }
    };
    let destinations = lock_reviewed_destinations(conn, desired)
        .await
        .map_err(internal)?
        .ok_or_else(changed)?;
    let encoded = serde_json::to_vec(&(
        "anima/hosting/device-threshold/actual-review/v1",
        scope.request.proposal_digest.as_slice(),
        &rule,
        &destinations,
    ))
    .map_err(internal)?;
    let mut reviewed = [0_u8; 32];
    reviewed.copy_from_slice(digest(&SHA256, &encoded).as_ref());
    Ok(Snapshot {
        rule,
        digest: reviewed,
        destinations,
    })
}

impl DeviceThresholdMetric {
    pub(super) fn from_storage_str(kind: &str) -> Option<Self> {
        match kind {
            "cpu_percent" => Some(Self::Cpu),
            "memory_percent" => Some(Self::Memory),
            _ => None,
        }
    }

    pub(super) const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu_percent",
            Self::Memory => "memory_percent",
        }
    }
}

pub(super) fn changed() -> async_graphql::Error {
    coded(
        "That threshold request or its review changed or expired.",
        ErrorCode::Conflict,
    )
}
