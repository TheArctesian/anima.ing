//! `startRollout`, `pauseRollout`, `stopRollout` and `rollBackRollout` (ROL-022, ROL-025, ROL-027).

use async_graphql::{Context, ID, Result};
use serde_json::json;

use super::{
    super::{
        aim::Phase,
        model::{Machine, Release},
        push::continued,
        steps::planned_steps,
        store::{self, Begun, Mark, Opening},
    },
    failed,
    types::RolloutView,
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, schema_dependency},
    fleet::{
        access::person_only,
        builds::Version,
        devices,
        events::{AuditAction, AuditTarget, Bus, Severity, Source, Trail, TrailEntry},
        metrics,
    },
    ids::{DeviceId, RolloutId},
};

/// The audit target of each change of a rollout.
const TARGET: AuditTarget = AuditTarget::Setting("updates.rollout");

fn conflict(message: &str) -> async_graphql::Error {
    coded(message, ErrorCode::Conflict)
}

fn entry(action: AuditAction, message: String, change: serde_json::Value) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message,
        action,
        target: TARGET,
        change,
    }
}

/// `CONFLICT` while a rollout runs or is paused: one rollout at a time.
/// Each machine as the rules read it at `now`, with the daemon tokens that ended (ROL-043).
async fn machines_now(
    db: &sqlx::PgPool,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<Machine>> {
    let recorded = store::machines(db).await.map_err(failed)?;
    let devices: Vec<DeviceId> = recorded.iter().map(|machine| machine.device).collect();
    let ended = metrics::ended_daemon_tokens(db, &devices, now)
        .await
        .map_err(crate::api_errors::internal)?;
    let hubs = devices::hub_computers(db)
        .await
        .map_err(crate::api_errors::internal)?;
    Ok(recorded
        .iter()
        .map(|machine| {
            machine
                .machine(now, ended.contains(&machine.device))
                .on_hubs(&hubs)
        })
        .collect())
}

/// Starts a rollout of `version` to each machine that can take it; the first machine is
/// `first`, or the one that ROL-025 chooses.
pub(super) async fn start(
    ctx: &Context<'_>,
    version: &str,
    first: Option<&ID>,
) -> Result<RolloutView> {
    person_only(ctx)?;
    let version: Version = version.parse().map_err(|_| {
        coded(
            "The version is not MAJOR.MINOR.PATCH.",
            ErrorCode::Validation,
        )
    })?;
    let first = first
        .map(|id| id.parse::<DeviceId>())
        .transpose()
        .map_err(|_| coded("No such device.", ErrorCode::NotFound))?;
    let trail = Trail::from_context(ctx)?;
    let db = crate::api_errors::pool(ctx)?;
    let releases: Vec<Release> = store::held(db)
        .await
        .map_err(failed)?
        .into_iter()
        .map(|held| held.release)
        .collect();
    if !releases.iter().any(|release| release.version == version) {
        return Err(conflict(
            "The hub holds no checked release of this version.",
        ));
    }
    let machines = machines_now(db, trail.now).await?;
    let Some(steps) = planned_steps(&machines, version, &releases, first) else {
        return Err(conflict("No machine can take this release now."));
    };
    let mut tx = begin(ctx).await?;
    let begun = Begun {
        version,
        automatic: false,
        first_device: steps.first().and_then(|step| step.first().copied()),
        steps: &steps,
    };
    let Opening::Opened(id) = store::begin(&mut tx, begun, trail.now)
        .await
        .map_err(failed)?
    else {
        return Err(conflict("A rollout is in progress."));
    };
    let machines_count = steps.iter().map(Vec::len).sum::<usize>();
    let message = format!("Rollout of daemon {version} started to {machines_count} machines.");
    let change = json!({ "version": version.to_string(), "machines": machines_count });
    trail
        .write(&mut tx, entry(AuditAction::Start, message, change))
        .await
        .map_err(failed)?;
    let rollout = store::by_id(&mut tx, id).await.map_err(failed)?;
    commit(tx).await?;
    rollout
        .as_ref()
        .map(RolloutView::from)
        .ok_or_else(|| conflict("The rollout ended meanwhile."))
}

#[derive(Clone, Copy)]
pub(super) enum Change {
    Pause(bool),
    Stop,
    RollBack,
}

/// Pauses, continues, stops or rolls back the rollout `id`.
pub(super) async fn change(ctx: &Context<'_>, id: &ID, change: Change) -> Result<RolloutView> {
    person_only(ctx)?;
    let id: RolloutId = id
        .parse()
        .map_err(|_| coded("No such rollout.", ErrorCode::NotFound))?;
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let rollout = store::by_id(&mut tx, id)
        .await
        .map_err(failed)?
        .ok_or_else(|| coded("No such rollout.", ErrorCode::NotFound))?;
    let phase = rollout.phase();
    let open = matches!(phase, Phase::Running | Phase::Paused);
    let version = rollout.version;
    let (mark, action, message) = match change {
        Change::Pause(true) if open => (
            Mark::Paused(true),
            AuditAction::Pause,
            format!("Rollout of daemon {version} paused."),
        ),
        Change::Pause(false) if open && rollout.stopped_for.is_some() => (
            Mark::Continued,
            AuditAction::Resume,
            format!("Rollout of daemon {version} continued past the machine that stopped it."),
        ),
        Change::Pause(false) if open => (
            Mark::Paused(false),
            AuditAction::Resume,
            format!("Rollout of daemon {version} continued."),
        ),
        Change::Stop if open => (
            Mark::Stopped,
            AuditAction::End,
            format!("Rollout of daemon {version} stopped."),
        ),
        Change::RollBack if phase != Phase::RolledBack => (
            Mark::RolledBack,
            AuditAction::Update,
            format!("Rollout of daemon {version} rolled back."),
        ),
        _ => return Err(conflict("The rollout is not in a state that permits this.")),
    };
    let continued_past = rollout.stopped_for.filter(|_| mark == Mark::Continued);
    let now = trail.now;
    store::mark(&mut tx, id, mark, trail.now)
        .await
        .map_err(failed)?;
    let change = json!({ "rollout": id.to_string(), "version": version.to_string() });
    trail
        .write(&mut tx, entry(action, message, change))
        .await
        .map_err(failed)?;
    let after = store::by_id(&mut tx, id).await.map_err(failed)?;
    commit(tx).await?;
    report_continued(ctx, continued_past, now).await?;
    after
        .as_ref()
        .map(RolloutView::from)
        .ok_or_else(|| coded("No such rollout.", ErrorCode::NotFound))
}

/// The update check of the machine that a continue went past goes Up (R-908 item 1).
async fn report_continued(
    ctx: &Context<'_>,
    past: Option<DeviceId>,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<()> {
    let Some(device) = past else {
        return Ok(());
    };
    let (db, bus) = (
        schema_dependency::<sqlx::PgPool>(ctx)?,
        schema_dependency::<Bus>(ctx)?,
    );
    continued((db, bus), device, now).await.map_err(failed)
}
