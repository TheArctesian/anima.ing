//! Admission and lease fencing for the device lane of K10.

mod android_offers;
mod authority;
mod enqueue;
mod expiry;
pub(crate) mod graphql;
mod reports;
mod store;
#[cfg(test)]
mod tests;

pub(in crate::work::jobs) use expiry::end_lost;
pub(crate) use {enqueue::enqueue_in, reports::report_in};

use chrono::{DateTime, Utc};
use daemon_core::wire::{Claim, DeviceParameters, DeviceScope, WorkKind, WorkType};
use sqlx::PgConnection;

use super::{Claimed, Error, Job, hosting, lifecycle, store as job_store, trail};
use crate::{
    clock::Clock,
    fleet::{
        device_leases::{self as leases, Attempt, LeaseScope, Worker},
        events::ClientAddr,
    },
    ids::{DeviceId, OperatorId},
};

pub(crate) fn advertised(claim: &Claim) -> bool {
    claim.kinds.contains(&WorkKind::Host) && claim.types.iter().any(|kind| kind.is_device())
}

pub(crate) fn exclusive(claim: &Claim) -> bool {
    claim.kinds.contains(&WorkKind::Host)
        && !claim.types.is_empty()
        && claim.types.iter().all(|kind| kind.is_device())
}

pub(in crate::work::jobs) async fn offer(
    conn: &mut PgConnection,
    worker: Worker,
    claim: &Claim,
    (client, clock): (ClientAddr, &dyn Clock),
) -> Result<Option<Claimed>, Error> {
    lock(conn, worker.account).await?;
    let known = job_store::machine_locked(conn, worker.node).await?;
    let blocked =
        known.is_some_and(|known| known.excluded || super::placement::is_off(&known, clock.now()));
    let now = clock.now();
    android_offers::refresh(conn, worker, claim, (blocked, now)).await?;
    if store::busy(conn, worker.account, worker.node).await? {
        return Ok(None);
    }
    let types: Vec<_> = claim
        .types
        .iter()
        .copied()
        .filter(|kind| {
            *kind == WorkType::DeviceReclaim
                || (*kind == WorkType::DevicePrepare
                    && !blocked
                    && !claim.unclean
                    && (claim.os != daemon_core::wire::WorkOs::Linux || exclusive(claim)))
        })
        .map(WorkType::as_str)
        .collect();

    let Some(waiting) = store::next(
        conn,
        (worker.account, worker.node, claim.os),
        (&types, clock.now()),
    )
    .await?
    else {
        return Ok(None);
    };
    claim_next(conn, worker, &waiting, (client, clock)).await
}

async fn claim_next(
    conn: &mut PgConnection,
    worker: Worker,
    waiting: &Job,
    (client, clock): (ClientAddr, &dyn Clock),
) -> Result<Option<Claimed>, Error> {
    let kind = waiting.asked.work_type;
    let requested = parameters(waiting)?;
    let scope = requested.scope();
    if !store::receipt(conn, waiting.id, worker.account)
        .await?
        .is_some_and(|row| row.matches(scope, kind))
    {
        return Err(Error::Unreadable);
    }
    let allowed = kind != WorkType::DevicePrepare
        || authority::prepare_is_allowed(conn, (worker.account, lease_scope(scope)), clock).await?;
    let now = clock.now();
    if !allowed {
        retire(conn, waiting, (worker.node, client, now)).await?;
    }
    if !allowed || store::timed_out(waiting, now) {
        return Ok(None);
    }
    if let DeviceParameters::Prepare(prepare) = &requested
        && let daemon_core::wire::DeviceSpec::AndroidEmulator { image, device_type } = &prepare.spec
        && !android_offers::offered_for(conn, worker, (image, device_type), clock.now()).await?
    {
        return Ok(None);
    }
    let job = lifecycle::claimed(waiting, worker.node, now);
    let claim = attempt(worker, &job)?;
    let accepted = leases::edit_in(conn, worker.account, |book| match kind {
        WorkType::DevicePrepare => book.bind_prepare(lease_scope(scope), claim, clock.now()),
        WorkType::DeviceReclaim => book.bind_reclaim(lease_scope(scope), claim, clock.now()),
        _ => Err(leases::Error::Validation),
    })
    .await?;
    if accepted.is_err() {
        retire(conn, waiting, (worker.node, client, clock.now())).await?;
        return Ok(None);
    }
    job_store::save(conn, &job).await?;
    trail::host_started(conn, &job, (worker.node, client, now)).await?;
    Ok(Some(Claimed::Host(Box::new(hosting::wire_item(&job)))))
}

async fn retire(
    conn: &mut PgConnection,
    job: &Job,
    (node, client, now): (DeviceId, ClientAddr, DateTime<Utc>),
) -> Result<(), Error> {
    let ended = lifecycle::orphan(job, now);
    job_store::save(conn, &ended).await?;
    trail::attempt_ended(conn, &ended, (node, "lease_unavailable"), (client, now)).await
}

async fn lock(conn: &mut PgConnection, account: OperatorId) -> Result<(), Error> {
    Ok(leases::lock_in(conn, account).await?)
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

pub(crate) fn worker(account: OperatorId, node: DeviceId) -> Worker {
    Worker { account, node }
}
