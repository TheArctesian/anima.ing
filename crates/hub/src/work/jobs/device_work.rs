//! Admission and lease fencing for the device lane of K10.

mod enqueue;
mod expiry;
mod reports;
#[cfg(test)]
mod tests;

pub(crate) use enqueue::enqueue_in;
pub(in crate::work::jobs) use {expiry::end_lost, reports::report_in};

use chrono::{DateTime, Utc};
use daemon_core::wire::{Claim, DeviceParameters, DeviceScope, WorkKind, WorkOs, WorkType};
use sqlx::PgConnection;

use super::{Claimed, Error, Job, hosting, lifecycle, store, trail};
use crate::{
    fleet::{
        device_leases::{self as leases, Attempt, LeaseScope, Worker},
        events::ClientAddr,
    },
    ids::{DeviceId, OperatorId},
};

pub(crate) fn advertised(claim: &Claim) -> bool {
    claim.os == WorkOs::Macos
        && claim.kinds.contains(&WorkKind::Host)
        && claim.types.iter().any(|kind| kind.is_device())
}

pub(in crate::work::jobs) fn exclusive(claim: &Claim) -> bool {
    advertised(claim) && claim.types.iter().all(|kind| kind.is_device())
}

pub(in crate::work::jobs) async fn claim_exclusive(
    conn: &mut PgConnection,
    (account, node, claim): (Option<OperatorId>, DeviceId, &Claim),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Claimed, Error> {
    let Some(account) = account else {
        return Ok(Claimed::Nothing);
    };
    lock(conn, account).await?;
    if store::device_work::busy(conn, account, node).await? {
        return Ok(Claimed::Nothing);
    }
    let blocked = store::machine_locked(conn, node)
        .await?
        .is_some_and(|known| known.excluded || super::placement::is_off(&known, now));
    Ok(claim_next(
        conn,
        worker(account, node),
        (claim, !blocked && !claim.unclean),
        (client, now),
    )
    .await?
    .unwrap_or(Claimed::Nothing))
}

pub(in crate::work::jobs) async fn claim_next(
    conn: &mut PgConnection,
    worker: Worker,
    (claim, allow_prepare): (&Claim, bool),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Option<Claimed>, Error> {
    let types: Vec<_> = claim
        .types
        .iter()
        .copied()
        .filter(|kind| {
            *kind == WorkType::DeviceReclaim || (*kind == WorkType::DevicePrepare && allow_prepare)
        })
        .map(WorkType::as_str)
        .collect();
    let Some(waiting) =
        store::device_work::next(conn, (worker.account, worker.node), (&types, now)).await?
    else {
        return Ok(None);
    };
    let job = lifecycle::claimed(&waiting, worker.node, now);
    let scope = parameters(&job)?.scope();
    if !store::device_work::receipt(conn, job.id, worker.account)
        .await?
        .is_some_and(|row| row.matches(scope, job.asked.work_type))
    {
        return Err(Error::Unreadable);
    }
    let claim = attempt(worker, &job)?;
    let accepted = leases::store::edit_in(conn, worker.account, |book| match job.asked.work_type {
        WorkType::DevicePrepare => book.bind_prepare(lease_scope(scope), claim, now),
        WorkType::DeviceReclaim => book.bind_reclaim(lease_scope(scope), claim, now),
        _ => Err(leases::Error::Validation),
    })
    .await?;
    if accepted.is_err() {
        let ended = lifecycle::orphan(&waiting, now);
        store::save(conn, &ended).await?;
        trail::attempt_ended(
            conn,
            &ended,
            (worker.node, "lease_unavailable"),
            (client, now),
        )
        .await?;
        return Ok(None);
    }
    store::save(conn, &job).await?;
    trail::host_started(conn, &job, (worker.node, client, now)).await?;
    Ok(Some(Claimed::Host(Box::new(hosting::wire_item(&job)))))
}

pub(in crate::work::jobs) async fn lock(
    conn: &mut PgConnection,
    account: OperatorId,
) -> Result<(), Error> {
    Ok(leases::store::lock_in(conn, account).await?)
}

fn attempt(worker: Worker, job: &Job) -> Result<leases::Claim, Error> {
    let attempt = i32::try_from(job.attempt).map_err(|_| Error::Unreadable)?;
    Ok(leases::Claim {
        worker,
        attempt: Attempt {
            job: job.id,
            attempt,
        },
    })
}

const fn lease_scope(scope: DeviceScope) -> LeaseScope {
    LeaseScope {
        lease: scope.lease,
        generation: scope.generation.get(),
    }
}

fn parameters(job: &Job) -> Result<DeviceParameters, Error> {
    DeviceParameters::decode(job.asked.work_type, &job.asked.parameters)
        .map_err(|_| Error::Unreadable)
}

pub(in crate::work::jobs) fn worker(account: OperatorId, node: DeviceId) -> Worker {
    Worker { account, node }
}
