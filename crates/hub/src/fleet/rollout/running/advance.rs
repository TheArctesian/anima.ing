//! One turn of the rollouts: the open rollout takes its next move (ROL-026, ROL-027, ROL-039), and
//! the hub starts the automatic rollout of its own version when none is open (ROL-046, ROL-047).
//! A rollout reads each machine from what its newest batch said; a machine with no batch in
//! 30 seconds is not connected and leaves its step (ROL-039).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    Error,
    aim::Phase,
    model::{Machine, Release},
    progress::{Next, next},
    push::stopped_at,
    release::hub_release,
    steps::planned_steps,
    store::{self, Automatically, Begun, Mark, Opening, RecordedRollout, StepMark},
    window::may_start,
};
use crate::fleet::{
    devices,
    events::{self, ActorKind, Bus, NewEvent, Severity, Source},
};

/// Moves the open rollout one step, or starts the automatic one.
///
/// # Errors
///
/// The database failed.
pub(super) async fn advance(db: &PgPool, bus: &Bus, now: DateTime<Utc>) -> Result<(), Error> {
    let (setting, _) = store::read(db).await?;
    let hubs = devices::hub_computers(db).await.map_err(Error::Devices)?;
    let machines: Vec<Machine> = store::machines(db)
        .await?
        .iter()
        .map(|recorded| recorded.machine(now, false).on_hubs(&hubs))
        .collect();
    let rollouts = store::newest(db).await?;
    let open = rollouts
        .iter()
        .find(|rollout| matches!(rollout.phase(), Phase::Running | Phase::Paused));
    let Some(open) = open else {
        if setting.automatically != Automatically::Off {
            start_automatic(db, &machines, &rollouts, now).await?;
        }
        return Ok(());
    };
    let may = !open.automatic || may_start(setting.window.as_ref(), now);
    match next(&open.rollout(), &machines, now) {
        Next::Start(position) if open.phase() == Phase::Running && may => {
            store::mark_step(db, open.id, StepMark::Started(position), now).await?;
        }
        Next::Good(position) => {
            store::mark_step(db, open.id, StepMark::Good(position), now).await?;
        }
        Next::Stop(device) if open.stopped_for.is_none() => {
            halt(db, bus, (open, device), now).await?;
        }
        Next::Finish => {
            let mut conn = db.acquire().await?;
            store::mark(&mut conn, open.id, Mark::Finished, now).await?;
        }
        Next::Start(_) | Next::Stop(_) | Next::Wait => {}
    }
    Ok(())
}

/// The machine rolled back or refused: no new step starts until the operator continues, the
/// event says so, and the update check of the machine goes Down (ROL-027, ROL-050, R-908 item 1).
async fn halt(
    db: &PgPool,
    bus: &Bus,
    (rollout, device): (&RecordedRollout, crate::ids::DeviceId),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let name = devices::get(db, device)
        .await
        .map_or_else(|_| device.to_string(), |found| found.name);
    let mut tx = db.begin().await?;
    store::mark(&mut tx, rollout.id, Mark::HaltedFor(device), now).await?;
    let event = NewEvent {
        severity: Severity::Error,
        source: Source::Hub,
        device: Some((device, name.clone())),
        message: format!(
            "The rollout of daemon {} stopped: {name} rolled back or refused it. No new step starts \
             until an operator continues or rolls back.",
            rollout.version
        ),
        actor: ActorKind::Hub,
    };
    events::record(&mut tx, bus, now, event).await?;
    tx.commit().await?;
    stopped_at((db, bus), device, now).await
}

/// Starts the automatic rollout of this program's own version once: only for a held release that
/// an automatic rollout may take (ROL-036), and never again for the same version (ROL-050).
async fn start_automatic(
    db: &PgPool,
    machines: &[Machine],
    rollouts: &[RecordedRollout],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let Some(version) = hub_release() else {
        return Ok(());
    };
    if rollouts.iter().any(|rollout| rollout.version == version) {
        return Ok(());
    }
    let held = store::held(db).await?;
    let takes = held
        .iter()
        .any(|one| one.release.version == version && !one.restore_needed);
    if !takes {
        return Ok(());
    }
    let releases: Vec<Release> = held.iter().map(|one| one.release).collect();
    let Some(steps) = planned_steps(machines, version, &releases, None) else {
        return Ok(());
    };
    let begun = Begun {
        version,
        automatic: true,
        first_device: steps.first().and_then(|step| step.first().copied()),
        steps: &steps,
    };
    let mut tx = db.begin().await?;
    // A press that opened a rollout meanwhile wins; the transaction is dropped.
    if let Opening::Opened(_) = store::begin(&mut tx, begun, now).await? {
        tx.commit().await?;
    }
    Ok(())
}
