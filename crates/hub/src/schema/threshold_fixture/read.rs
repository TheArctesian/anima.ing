//! The scoped device read carries observations, incident state, and mute separately.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum derive generates async trait implementations"
)]

use async_graphql::{Context, Enum, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{authority, limits};
use crate::{
    api_errors::{internal, invalid, pool},
    fleet::{
        access::Authenticated,
        checks::thresholds::projection::{RuleStatus, exact_rule_status},
        metrics::source_uses_fixture_profile,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub(super) enum DeviceThresholdMetric {
    Cpu,
    Memory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
enum DeviceThresholdEvidenceState {
    Unknown,
    Stale,
    Above,
    Below,
    Mixed,
}

#[derive(SimpleObject)]
struct DeviceThresholdEvidence {
    state: DeviceThresholdEvidenceState,
    window_end: Option<DateTime<Utc>>,
    observed_at: Option<DateTime<Utc>>,
    expected_slots: i32,
    observed_slots: i32,
    minute_means_percent: Vec<Option<f64>>,
}

#[derive(SimpleObject)]
struct DeviceThresholdIncident {
    id: ID,
    opened_window_end: DateTime<Utc>,
}

#[derive(SimpleObject)]
pub(super) struct DeviceThresholdAlert {
    id: ID,
    revision: ID,
    metric: DeviceThresholdMetric,
    threshold_basis_points: i32,
    evidence: DeviceThresholdEvidence,
    incident: Option<DeviceThresholdIncident>,
    mute_until: Option<DateTime<Utc>>,
    delivery_muted: bool,
}

impl DeviceThresholdAlert {
    fn project(rule: RuleStatus, profile_matches: bool, now: DateTime<Utc>) -> Option<Self> {
        let metric = match rule.kind.as_str() {
            "cpu_percent" => DeviceThresholdMetric::Cpu,
            "memory_percent" => DeviceThresholdMetric::Memory,
            _ => return None,
        };
        let current = profile_matches && rule.evidence_is_current(now);
        let state = match (rule.observation.as_str(), current, rule.window_end) {
            ("above", true, _) => DeviceThresholdEvidenceState::Above,
            ("below", true, _) => DeviceThresholdEvidenceState::Below,
            ("mixed", true, _) => DeviceThresholdEvidenceState::Mixed,
            (_, false, Some(_)) => DeviceThresholdEvidenceState::Stale,
            _ => DeviceThresholdEvidenceState::Unknown,
        };
        let incident =
            rule.incident_id
                .zip(rule.opened_window_end)
                .map(|(id, opened_window_end)| DeviceThresholdIncident {
                    id: ID(id.to_string()),
                    opened_window_end,
                });
        let minute_means_percent = if current {
            rule.minute_sums
                .into_iter()
                .take(3)
                .map(|sum| {
                    sum.and_then(|sum| u32::try_from(sum).ok())
                        .map(|sum| f64::from(sum) / 60_000.0)
                })
                .collect()
        } else {
            vec![None; 3]
        };
        Some(Self {
            id: ID(rule.id.to_string()),
            revision: ID(rule.revision.to_string()),
            metric,
            threshold_basis_points: rule.threshold_basis_points,
            evidence: DeviceThresholdEvidence {
                state,
                window_end: rule.window_end,
                observed_at: rule.collected_at,
                expected_slots: 18,
                observed_slots: if current {
                    i32::from(rule.observed_slots)
                } else {
                    0
                },
                minute_means_percent,
            },
            incident,
            mute_until: rule.mute_until,
            delivery_muted: rule.mute_until.is_some_and(|until| now < until),
        })
    }
}

#[derive(Default)]
pub struct DeviceThresholdAlertsQuery;

#[Object]
impl DeviceThresholdAlertsQuery {
    #[graphql(guard = "Authenticated")]
    async fn device_threshold_alerts(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<Vec<DeviceThresholdAlert>> {
        if !cfg!(any(test, feature = "test-support")) {
            return Err(authority::unavailable());
        }
        let _permit = limits::projection(ctx)?;
        let device = device_id
            .parse::<uuid::Uuid>()
            .ok()
            .filter(|id| !id.is_nil() && id.to_string() == device_id.as_str())
            .ok_or_else(|| {
                invalid(&[crate::api_errors::FieldError::new(
                    "deviceId",
                    "Enter an exact device UUID.",
                )])
            })?
            .into();
        let clock = authority::clock(ctx)?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let scope = authority::lock(ctx, &mut tx, device).await?;
        scope.confirm(clock.now())?;
        let rows = exact_rule_status(&mut tx, scope.device)
            .await
            .map_err(internal)?;
        let mut bound = Vec::with_capacity(rows.len());
        for rule in rows {
            let matches =
                source_uses_fixture_profile(&mut tx, &scope.profile, rule.source_generation)
                    .await
                    .map_err(internal)?;
            bound.push((rule, matches));
        }
        let now = clock.now();
        scope.confirm(now)?;
        let alerts = bound
            .into_iter()
            .map(|(rule, matches)| {
                DeviceThresholdAlert::project(rule, matches, now).ok_or_else(authority::unavailable)
            })
            .collect::<Result<Vec<_>>>()?;
        tx.commit().await.map_err(internal)?;
        scope.confirm(clock.now())?;
        Ok(alerts)
    }
}
