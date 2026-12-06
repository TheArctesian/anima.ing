use chrono::{DateTime, Utc};
use daemon_core::wire::{
    DeviceGeneration, DeviceKind, DeviceParameters, DevicePlatform, DevicePrepare, DeviceReclaim,
    DeviceSpec, Limits, WorkKind, WorkType,
};
use sqlx::PgConnection;

use super::{
    android_offers,
    leases::{self, Kind, LeaseScope, Platform, QueueWork, Spec},
    store,
};
use crate::{
    ids::{DeviceId, JobId, OperatorId},
    work::jobs::{Asker, Error, NewJob, Target, queued, store as job_store, trail},
};

const LIMITS: Limits = Limits {
    seconds: 600,
    idle_seconds: 1,
    memory_bytes: 1,
    disk_bytes: 1,
    orphan_seconds: 1,
};

/// Queue a typed effect for the already-authorized lease in the caller's transaction.
///
/// # Errors
/// The lease has no current work to queue, or the transaction cannot store the queue item.
pub(crate) async fn enqueue_in(
    conn: &mut PgConnection,
    (account, scope): (OperatorId, LeaseScope),
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<JobId, Error> {
    let work = leases::edit_in(conn, account, |book| {
        let work = book.work_to_queue(account, scope, now)?;
        if matches!(work, QueueWork::Prepare { .. }) {
            book.queued(account, scope, now)?;
        }
        Ok(work)
    })
    .await?
    .map_err(|_| Error::Invalid("the device lease has no current work to queue"))?;
    save(conn, (account, scope, work), (asker, now)).await
}

pub(super) async fn enqueue_if_releasing(
    conn: &mut PgConnection,
    (account, scope): (OperatorId, LeaseScope),
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<(), Error> {
    let work = leases::edit_in(conn, account, |book| {
        book.work_to_queue(account, scope, now)
    })
    .await?;
    if let Ok(work @ QueueWork::Reclaim { .. }) = work {
        save(conn, (account, scope, work), (asker, now)).await?;
    }
    Ok(())
}

async fn save(
    conn: &mut PgConnection,
    (account, scope, work): (OperatorId, LeaseScope, QueueWork),
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<JobId, Error> {
    let (kind, machine, body) = request(scope, work)?;
    let parameters = DeviceParameters::decode(kind, &body)
        .map_err(|_| Error::Invalid("the lease does not have an eligible device spec"))?;
    let scope = parameters.scope();
    if let Some(id) = store::existing(conn, account, scope, kind).await? {
        return Ok(id);
    }
    if let DeviceParameters::Prepare(prepare) = &parameters
        && let DeviceSpec::AndroidEmulator { image, device_type } = &prepare.spec
        && !android_offers::available(conn, account, (image, device_type), now).await?
    {
        return Err(Error::Invalid(
            "the exact Android emulator offer has expired or been withdrawn",
        ));
    }
    let job = queued(
        NewJob {
            work_type: kind,
            kind: WorkKind::Host,
            os: None,
            architecture: None,
            project: None,
            target: Target::Host,
            parameters: body,
            secrets: Vec::new(),
            limits: LIMITS,
            machine,
        },
        now,
    );
    job_store::insert(conn, &job, None).await?;
    store::bind(conn, &job, account, scope).await?;
    trail::queued(conn, &job, asker, now).await?;
    Ok(job.id)
}

fn request(
    scope: LeaseScope,
    work: QueueWork,
) -> Result<(WorkType, Option<DeviceId>, serde_json::Value), Error> {
    let lease = scope.lease;
    let generation = DeviceGeneration::try_from(scope.generation).map_err(|_| Error::Unreadable)?;
    let (kind, node, body) = match work {
        QueueWork::Prepare { request, node } => {
            let platform = match request.platform {
                Platform::Ios => DevicePlatform::Ios,
                Platform::Android => DevicePlatform::Android,
            };
            let kind = match request.kind {
                Kind::Simulator => DeviceKind::Simulator,
                Kind::Emulator => DeviceKind::Emulator,
                Kind::TestPhone => DeviceKind::TestPhone,
            };
            let spec = match request.spec {
                Spec::IosSimulator {
                    runtime,
                    device_type,
                } => DeviceSpec::IosSimulator {
                    runtime,
                    device_type,
                },
                Spec::AndroidEmulator { image, device_type } => {
                    DeviceSpec::AndroidEmulator { image, device_type }
                }
                Spec::TestPhone { reference } => DeviceSpec::TestPhone { device: reference },
            };
            let body = serde_json::to_value(DevicePrepare {
                lease,
                generation,
                platform,
                kind,
                spec,
            });
            (WorkType::DevicePrepare, node, body)
        }
        QueueWork::Reclaim { worker } => (
            WorkType::DeviceReclaim,
            Some(worker.node),
            serde_json::to_value(DeviceReclaim { lease, generation }),
        ),
    };
    Ok((kind, node, body.map_err(|_| Error::Unreadable)?))
}
