//! One turn of the rollouts: the open rollout takes its next move (ROL-026, ROL-027, ROL-039), and
//! the hub starts the automatic rollout of its own version when none is open (ROL-046, ROL-047).
//! A rollout reads each machine from what its newest batch said; a machine with no batch in
//! 30 seconds is not connected and leaves its step (ROL-039), unless the hub sends it a file now.

use std::net::{IpAddr, Ipv4Addr};

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgPool;

use super::super::{
    Error,
    aim::Phase,
    model::{Machine, Release},
    progress::{Next, next},
    push::stopped_at,
    steps::planned_steps,
    store::{self, Begun, Mark, Opening, RecordedRollout, StepMark},
    window::{Automatically, may_start},
};
use crate::{
    fleet::{
        builds::Version,
        devices,
        events::{
            AuditAction, AuditTarget, Bus, ClientAddr, Operator, Severity, Source, Trail,
            TrailEntry,
        },
    },
    ids::DeviceId,
};

/// The address of the audit entry of an automatic start or a halt: no person and no address asked
/// (LOG-014).
const HUB_CLIENT: ClientAddr = ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST));

/// What one turn reads from outside the database: the time, the release version of this program
/// (ROL-051; `None` for a build with none), and the devices that ask for a file or get one now.
#[derive(Clone, Debug)]
pub struct Tick {
    pub now: DateTime<Utc>,
    pub hub_version: Option<Version>,
    pub sending: Vec<DeviceId>,
}

/// Moves the open rollout one step, or starts the automatic one.
///
/// # Errors
///
/// The database failed.
pub async fn advance(db: &PgPool, bus: &Bus, tick: Tick) -> Result<(), Error> {
    let now = tick.now;
    let (setting, _) = store::read(db).await?;
    let hubs = devices::hub_computers(db).await.map_err(Error::Devices)?;
    let machines: Vec<Machine> = store::machines(db)
        .await?
        .iter()
        .map(|recorded| {
            recorded
                .machine(now, false)
                .on_hubs(&hubs)
                .sending(&tick.sending)
        })
        .collect();
    let rollouts = store::newest(db).await?;
    let open = rollouts
        .iter()
        .find(|rollout| matches!(rollout.phase(), Phase::Running | Phase::Paused));
    let Some(open) = open else {
        if let (Some(version), true) = (
            tick.hub_version,
            setting.automatically != Automatically::Off,
        ) {
            start_automatic((db, bus), &machines, version, now).await?;
        }
        return Ok(());
    };
    let may = !open.automatic || may_start(setting.automatically, setting.window.as_ref(), now);
    let held: Vec<Release> = store::held(db)
        .await?
        .iter()
        .map(|one| one.release)
        .collect();
    match next(&open.rollout(), &machines, &held, now) {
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

/// The machine rolled back or refused: the update check of the machine goes Down (ROL-050, R-908
/// item 1), no new step starts until the operator continues, and the audit entry of the stop (actor
/// Hub) and its event say so (ROL-022, ROL-027). The report comes first: when it fails, the halt is
/// not kept, so the next pass halts and reports again and no notification is lost. When the halt
/// fails after the report, the next pass reports Down once more.
async fn halt(
    db: &PgPool,
    bus: &Bus,
    (rollout, device): (&RecordedRollout, DeviceId),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    stopped_at((db, bus), device, now).await?;
    let name = devices::get(db, device)
        .await
        .map_or_else(|_| device.to_string(), |found| found.name);
    let mut tx = db.begin().await?;
    store::mark(&mut tx, rollout.id, Mark::HaltedFor(device), now).await?;
    let version = rollout.version.to_string();
    let entry = TrailEntry {
        source: Source::Hub,
        severity: Severity::Error,
        device: Some((device, name.clone())),
        message: format!(
            "The rollout of daemon {version} stopped: {name} rolled back or refused it. No new step \
             starts until an operator continues or rolls back."
        ),
        action: AuditAction::End,
        target: AuditTarget::Setting("updates.rollout"),
        change: json!({
            "rollout": rollout.id.to_string(), "version": version, "device": device.to_string(),
        }),
    };
    Trail::new(bus, (Operator::hub(), HUB_CLIENT), now)
        .write(&mut tx, entry)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Starts the automatic rollout of this program's own `version` once: only when each held record
/// of the version may be taken by an automatic rollout (ROL-036), and only when no rollout of the
/// version ever started (ROL-050). The read of the earlier rollouts has no limit, so a pass after
/// many newer rollouts tries no insert that `rollouts_automatic_once` refuses each time. The start
/// writes its audit entry and its event in its own transaction (ROL-022, ROL-052, LOG-005).
async fn start_automatic(
    (db, bus): (&PgPool, &Bus),
    machines: &[Machine],
    version: Version,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    if store::ever_started(db, version).await? {
        return Ok(());
    }
    let held = store::held(db).await?;
    let of_version: Vec<&store::Held> = held
        .iter()
        .filter(|one| one.release.version == version)
        .collect();
    let takes = !of_version.is_empty() && of_version.iter().all(|one| !one.restore_needed);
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
        let count = steps.iter().map(Vec::len).sum::<usize>();
        let entry = TrailEntry {
            source: Source::Hub,
            severity: Severity::Info,
            device: None,
            message: format!("Automatic rollout of daemon {version} started to {count} machines."),
            action: AuditAction::Start,
            target: AuditTarget::Setting("updates.rollout"),
            change: json!({ "version": version.to_string(), "machines": count, "automatic": true }),
        };
        Trail::new(bus, (Operator::hub(), HUB_CLIENT), now)
            .write(&mut tx, entry)
            .await?;
        tx.commit().await?;
    }
    Ok(())
}
