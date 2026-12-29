//! One accepted batch written in one transaction (K8 Section 4; MET-006, MET-015, MET-018,
//! MET-032, CAP-029; R-098 a, b, e; R-122; R-135; R-897; RA-075; R-905).
//! The device row is taken first, the order a device delete and a revoke use, so none deadlock.

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::{
    agent_usage::AgentUsage,
    device_key::KeyId,
    hardware::Hardware,
    inventory::Inventory,
    readings::Drive,
    wire::{
        BatchMachineCheck, BatchOsUpdate, BatchUpdate, ContainerUsageBatch, DaemonBuild,
        KeepAwakeMode, KeepAwakeState, Updater,
    },
    wire::{
        RefusalCode, SessionReferences, SessionReferencesReceipt, SignIns, SignInsReceipt,
        ThreadSummaries, ThreadSummariesReceipt, TokenHash,
    },
};
use sqlx::{PgConnection, PgPool};

use super::{
    samples::Rows,
    sign_ins::{AfterCommit, SignInCopies},
    threshold,
};
use crate::{
    clock::Clock,
    fleet::{
        agent_threads, agent_usage,
        devices::{self, Distribution, MetricsSource, network::NetworkInterface},
        events::{self, ActorKind, Bus, NewEvent, Severity, Source},
        machine_checks,
        metrics::{
            Battery, Gpu,
            ingest::{Error, need_gone, store},
            store::{self as metrics_store, Discovery},
        },
        os_updates, rollout,
    },
    ids::DeviceId,
};

const NEW_SERIES_SPAN: TimeDelta = TimeDelta::hours(1);

/// Per device per hour (R-098 e, CR-20), counted by the hub's creation time so point times cannot reset it.
/// One daemon has at most 623 series; the rest is room for parts that come and go within the hour.
pub(super) const MAX_NEW_SERIES: i64 = 1024;

pub(super) struct Push<'a> {
    pub(super) device: DeviceId,
    pub(super) name: &'a str,
    pub(super) token: TokenHash,
    /// `None`: the GPU set is unchanged; `Some(&[])`: the device has no GPUs now (R-098 b).
    pub(super) gpus: Option<&'a [Gpu]>,
    /// `None`: the drives are unchanged; `Some(&[])`: the device has no drives now (MET-027).
    pub(super) drives: Option<&'a [Drive]>,
    /// `None`: the batteries are unchanged; `Some(&[])`: the device has no battery now (MET-032).
    pub(super) batteries: Option<&'a [Battery]>,
    /// `None`: the network interfaces are unchanged; `Some`: they replace the stored ones
    /// (RA-075, TRL-004).
    pub(super) network_interfaces: Option<&'a [NetworkInterface]>,
    /// `None`: the tool inventory is unchanged; `Some`: it replaces the stored one (CAP-029).
    pub(super) inventory: Option<&'a Inventory>,
    pub(super) distribution: Option<&'a Distribution>,
    /// `None`: the hardware values are unchanged; `Some`: they replace the stored ones (CAP-032).
    pub(super) hardware: Option<&'a Hardware>,
    pub(super) location: Option<&'a daemon_core::wire::LocationReport>,
    pub(super) containers: Option<&'a ContainerUsageBatch>,
    /// The version of the daemon that sent the batch; `None` from a daemon older than R-122.
    pub(super) daemon_version: Option<&'a str>,
    /// The build of the daemon; `None` from a daemon older than R-897 (ROL-051).
    pub(super) daemon_build: Option<&'a DaemonBuild>,
    /// The `update` member; `None` from a daemon that cannot update itself (ROL-044).
    pub(super) update: Option<&'a BatchUpdate>,
    /// The `osUpdate` and `machineCheck` members; `None`: the daemon has no such report of Anima OS
    /// (R-905, AOS-048).
    pub(super) os_reports: (Option<&'a BatchOsUpdate>, Option<&'a BatchMachineCheck>),
    /// The `keepAwake` member; `None` from a daemon that does not take the setting (K8 Section 15).
    pub(super) keep_awake: Option<KeepAwakeState>,
    /// `None`: nothing new; `Some`: its state and session days are stored (R-135, AIS-020).
    pub(super) agent_usage: Option<&'a AgentUsage>,
    pub(super) agent_threads: Option<&'a ThreadSummaries>,
    /// `None`: the session references are unchanged; `Some`: a greater revision replaces them.
    pub(super) session_references: Option<&'a SessionReferences>,
    /// `None`: the sign-in states are unchanged; `Some`: a greater revision replaces them (K8
    /// Section 14.2).
    pub(super) sign_ins: Option<&'a SignIns>,
    /// The owner of the copies of sign-ins; a router without it (a test of metrics alone) keeps
    /// no sign-in state and names no receipt, so the daemon sends the states again.
    pub(super) copies: Option<&'a dyn SignInCopies>,
    pub(super) threshold_verification: Option<(&'a KeyId, &'a dyn Clock)>,
}

/// What a stored batch's optional members got, for the answer (K8 Sections 4.1 and 13.1).
pub(super) struct Receipts {
    pub(super) threads: Option<ThreadSummariesReceipt>,
    pub(super) sessions: Option<SessionReferencesReceipt>,
    pub(super) sign_ins: Option<SignInsReceipt>,
    /// When the daemon is to keep its computer awake (K8 Section 15).
    pub(super) keep_awake: Option<KeepAwakeMode>,
    /// Stops the runs of each copy of a sign-in that a sign-out on the node deleted, after the
    /// commit (`forgetSignIn`).
    pub(super) after: Option<AfterCommit>,
}

pub(super) enum Written {
    /// Stored, with how many of its samples were new.
    Kept(i64, Receipts),
    /// The source or token changed since the check (`TOKEN_REFUSED`), or it would pass [`MAX_NEW_SERIES`] (`MALFORMED`).
    Refused(RefusalCode),
}

pub(super) async fn write(
    db: &PgPool,
    bus: &Bus,
    (push, rows): (Push<'_>, &Rows),
    now: DateTime<Utc>,
) -> Result<Written, Error> {
    let mut tx = db.begin().await?;
    // Checked again under the row lock: a switch away from the daemon that committed meanwhile refuses the batch.
    match devices::lock_metrics_source(&mut tx, push.device).await {
        Ok(MetricsSource::Daemon) => {}
        Ok(MetricsSource::None | MetricsSource::Ssh) | Err(devices::Error::NotFound(_)) => {
            return Ok(Written::Refused(RefusalCode::TokenRefused));
        }
        Err(other) => return Err(Error::Devices(other)),
    }
    let Some(taken) = store::take_batch(&mut tx, push.device, push.token, now).await? else {
        return Ok(Written::Refused(RefusalCode::TokenRefused));
    };
    let note = record_daemon(&mut tx, bus, &push, now).await?;
    let since = now - NEW_SERIES_SPAN;
    let created = metrics_store::created_series(&mut tx, push.device, since, &rows.series).await?;
    if created > MAX_NEW_SERIES {
        return Ok(Written::Refused(RefusalCode::Malformed));
    }
    if write_announcements(&mut tx, bus, &push, now).await? {
        events::record(
            &mut tx,
            bus,
            now,
            NewEvent {
                severity: Severity::Info,
                source: Source::Metrics,
                device: Some((push.device, push.name.to_owned())),
                message: format!("Private remote access configured for {}.", push.name),
                actor: ActorKind::Hub,
            },
        )
        .await?;
    }
    let kept = write_points(&mut tx, &push, rows, now).await?;
    if taken.was_stale {
        events::record(&mut tx, bus, now, fresh_again(push.device, push.name)).await?;
    }
    if taken.needed {
        events::record(&mut tx, bus, now, need_gone(push.device, push.name)).await?;
    }
    let receipts = record_receipts(&mut tx, bus, &push, now).await?;
    tx.commit().await?;
    follow_update_check((db, bus), note, now).await;
    Ok(Written::Kept(kept, receipts))
}

/// After the commit: the batch is kept, so a fault of the update check costs only its report
/// (R-908 item 1).
async fn follow_update_check(
    (db, bus): (&PgPool, &Bus),
    note: rollout::push::CheckNote,
    now: DateTime<Utc>,
) {
    if let Err(error) = rollout::push::follow((db, bus), note, now).await {
        let fault = error.fault();
        tracing::warn!(
            domain = "rollout",
            fault,
            "the update check of a machine was not kept"
        );
    }
}

async fn write_points(
    conn: &mut PgConnection,
    push: &Push<'_>,
    rows: &Rows,
    now: DateTime<Utc>,
) -> Result<i64, Error> {
    metrics_store::add_series(conn, push.device, &rows.series, now).await?;
    let kept = metrics_store::add_points(conn, push.device, &rows.values).await?;
    threshold::observe(conn, push, rows).await?;
    Ok(kept)
}

async fn write_announcements(
    tx: &mut PgConnection,
    bus: &Bus,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    if let Some(gpus) = push.gpus {
        // No boot time: the daemon's own discovery cadence replaces the collector's boot check (MET-006).
        let discovery = Discovery {
            found_at: now,
            boot_at: None,
            gpus,
        };
        metrics_store::write_gpus(&mut *tx, push.device, discovery).await?;
    }
    if let Some(drives) = push.drives {
        metrics_store::write_drives(&mut *tx, push.device, drives, now).await?;
    }
    if let Some(batteries) = push.batteries {
        metrics_store::write_batteries(&mut *tx, push.device, batteries, now).await?;
    }
    let changed = write_machine(tx, bus, push, now).await?;
    if let Some(sample) = push.containers {
        metrics_store::container_usage::write(tx, push.device, sample, now).await?;
    }
    if let Some(usage) = push.agent_usage {
        agent_usage::record(&mut *tx, push.device, usage, now).await?;
    }
    Ok(changed)
}

async fn write_machine(
    tx: &mut PgConnection,
    bus: &Bus,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let mut changed = false;
    if let Some(inventory) = push.inventory {
        metrics_store::write_inventory(&mut *tx, push.device, inventory, now).await?;
        if inventory.os == daemon_core::inventory::Os::Android {
            devices::record_detected_os(&mut *tx, push.device, devices::OperatingSystem::Android)
                .await?;
        } else {
            changed = configure_access(tx, push.device, inventory).await?;
        }
    }
    if let Some(distribution) = push.distribution {
        devices::record_distribution(
            &mut *tx,
            push.device,
            distribution,
            Some(MetricsSource::Daemon),
        )
        .await?;
    }
    if let Some(report) = push.location {
        devices::map::record(tx, push.device, report).await?;
    }
    if let Some(hardware) = push.hardware {
        metrics_store::write_hardware(&mut *tx, push.device, hardware, now).await?;
    }
    if let Some(found) = push.network_interfaces {
        devices::record_network(&mut *tx, (bus, now), (push.device, push.name), found).await?;
    }
    Ok(changed)
}

async fn configure_access(
    tx: &mut PgConnection,
    device: DeviceId,
    inventory: &Inventory,
) -> Result<bool, Error> {
    let mut changed = false;
    if let Some(user) = &inventory.remote_vnc_user {
        changed |= devices::configure_private_vnc(&mut *tx, device, user).await?;
    }
    if let Some(access) = &inventory.remote_access {
        changed |= devices::configure_private_access(tx, device, access).await?;
    }
    Ok(changed)
}

/// What the batch says about the daemon itself: its version, its build, its update and the report
/// of Anima OS (R-122, R-897, R-905, K8 Sections 4 and 8.1), with the note for the update check of
/// its machine.
async fn record_daemon(
    tx: &mut PgConnection,
    bus: &Bus,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> Result<rollout::push::CheckNote, Error> {
    store::record_version(&mut *tx, push.device, push.daemon_version, now).await?;
    store::build::record(&mut *tx, push.device, push.daemon_build, now).await?;
    let (update, checks) = push.os_reports;
    os_updates::record_report(&mut *tx, push.device, update, now).await?;
    machine_checks::record(&mut *tx, push.device, checks, now).await?;
    let note = rollout::push::record_batch(tx, (bus, now), (push.device, push.name), arrival(push))
        .await?;
    Ok(note)
}

/// Keeps what the daemon does about the sleep of its computer; returns the mode that it is to
/// follow (K8 Section 15).
async fn record_keep_awake(
    tx: &mut PgConnection,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> Result<Option<KeepAwakeMode>, Error> {
    let hosts = crate::work::jobs::hosts_applications(tx, push.device, now).await?;
    Ok(devices::keep_awake::record(tx, push.device, (push.keep_awake, hosts)).await?)
}

/// What the batch says that the rules of a rollout read (K8 Section 8.1).
fn arrival<'a>(push: &Push<'a>) -> rollout::Arrival<'a> {
    rollout::Arrival {
        installed: push.daemon_version,
        anima_os: push
            .daemon_build
            .is_some_and(|build| build.updater.known() == Updater::AnimaOs),
        update: push.update,
    }
}

/// The one event of a daemon that sends again after it was marked stale (MET-018).
fn fresh_again(device: DeviceId, name: &str) -> NewEvent {
    NewEvent {
        severity: Severity::Info,
        source: Source::Metrics,
        device: Some((device, name.to_owned())),
        message: format!("The daemon on {name} sends metrics again."),
        actor: ActorKind::Hub,
    }
}

/// Stores the thread summaries, the session references and the sign-in states the batch carries
/// (K8 Sections 4.1, 13.1 and 14.2), each only when its revision is greater than the stored one, and
/// the state of "Keep awake" (K8 Section 15).
async fn record_receipts(
    tx: &mut PgConnection,
    bus: &Bus,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> Result<Receipts, Error> {
    let threads = agent_threads::record_announced(tx, push.device, push.agent_threads, now).await?;
    let sessions =
        agent_threads::sessions::record_listed(tx, push.device, push.session_references).await?;
    let (sign_ins, after) = match (push.sign_ins, push.copies) {
        (Some(report), Some(copies)) => {
            let (receipt, after) = copies
                .record(tx, (bus, push.device, now), report)
                .await
                .map_err(Error::SignIns)?;
            (Some(receipt), Some(after))
        }
        _ => (None, None),
    };
    Ok(Receipts {
        threads,
        sessions,
        sign_ins,
        keep_awake: record_keep_awake(tx, push, now).await?,
        after,
    })
}
