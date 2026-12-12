//! Test-build wiring for threshold decisions, keeping domain imports acyclic.

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    fleet::{
        checks::thresholds,
        metrics::{self, ThresholdMetric},
    },
    ids::DeviceId,
};

/// Evaluates one opted-in synthetic exact-device rule, with no notification transport.
///
/// # Errors
/// The rule, evidence or decision transaction could not be read or written.
pub async fn evaluate_threshold_fixture(
    db: &PgPool,
    scope: (DeviceId, Uuid),
    clock: &dyn Clock,
) -> Result<bool, FixtureThresholdError> {
    let Some(target) = thresholds::target_for_fixture(db, scope).await? else {
        return Ok(false);
    };
    let metric = match target.kind.as_str() {
        "cpu_percent" => ThresholdMetric::Cpu,
        "memory_percent" => ThresholdMetric::Memory,
        _ => return Ok(false),
    };
    let mut tx = db.begin().await?;
    let evidence = metrics::seal_threshold_window(
        &mut tx,
        (target.device_id, metric),
        (target.source_generation, clock),
    )
    .await?;
    let applied = if let Some(window) = evidence {
        let decided_at = thresholds::decide_for_fixture(
            &mut tx,
            &target,
            (
                window.generation,
                window.ends_at,
                window.minute_sums,
                window.observed_slots,
            ),
            clock,
        )
        .await?;
        if let Some(decided_at) = decided_at {
            let current = metrics::threshold_fixture_decision_is_current(
                &mut tx,
                (target.device_id, metric),
                (&window, decided_at),
                clock,
            )
            .await?;
            if !current {
                tx.rollback().await?;
                return Ok(false);
            }
        }
        decided_at.is_some()
    } else if metrics::threshold_fixture_scope_retired(
        &mut tx,
        (target.device_id, metric),
        target.source_generation,
    )
    .await?
    {
        thresholds::retire_fixture_rule(&mut tx, &target, clock).await?
    } else {
        false
    };
    tx.commit().await?;
    Ok(applied)
}

/// Errors from an isolated threshold fixture.
#[derive(Debug, thiserror::Error)]
pub enum FixtureThresholdError {
    #[error("threshold rule state could not be read or written")]
    Database(#[from] sqlx::Error),
    #[error("current threshold evidence could not be sealed")]
    Evidence(#[from] metrics::Error),
}
