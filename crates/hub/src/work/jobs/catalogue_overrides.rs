//! Private work placement and one-use file intake for the versioned H75 flow.

mod placement;
mod reports;
#[cfg(test)]
mod tests;

pub(in crate::work) use placement::recent_offer;
pub(super) use placement::{capability, fit_claim, locks_file, still_authorized};
pub(super) use reports::{record, replay};

use chrono::{DateTime, Utc};
use daemon_core::wire::{
    ADMISSION_PARAMETER_BYTES, ADMISSION_WORK_SECONDS, ApplicationAdmission, COMPOSE_FILE,
    CatalogueOverrideApply, ENVIRONMENT_FILE, Limits, OVERRIDE_APPLY_SECONDS, WorkKind, WorkOs,
    WorkType,
};
use sqlx::{PgConnection, PgPool};

use super::{ApplicationFiles, Error, Job, NewJob, Target, application_apply, queued, store};
use crate::{
    fleet::credentials::Vault,
    ids::{DeviceId, JobId},
};

pub(in crate::work) async fn enqueue_probe(
    conn: &mut PgConnection,
    device: DeviceId,
    parameters: &ApplicationAdmission,
    now: DateTime<Utc>,
) -> Result<Job, Error> {
    if !parameters.sound() {
        return Err(Error::Invalid(
            "the exact Catalogue admission probe is invalid",
        ));
    }
    let parameters = serde_json::to_value(parameters).map_err(|_| Error::Unreadable)?;
    if parameters.to_string().len() > ADMISSION_PARAMETER_BYTES {
        return Err(Error::Invalid(
            "the exact Catalogue admission probe is too large",
        ));
    }
    let job = queued(
        wanted(
            (device, WorkType::ApplicationAdmission),
            parameters,
            Vec::new(),
            ADMISSION_WORK_SECONDS,
        ),
        now,
    );
    store::insert(conn, &job, None).await?;
    Ok(job)
}

pub(in crate::work) async fn enqueue_apply(
    conn: &mut PgConnection,
    vault: &Vault,
    (device, mut parameters): (DeviceId, CatalogueOverrideApply),
    (files, now): (ApplicationFiles, DateTime<Utc>),
) -> Result<Job, Error> {
    let (files, published) = application_apply::checked(files).await?;
    parameters.file_sha256 = application_apply::hash(&files.compose);
    parameters.environment_sha256 = files.environment.as_ref().map(application_apply::hash);
    if !parameters.sound() {
        return Err(Error::Invalid(
            "the exact Catalogue override apply is invalid",
        ));
    }
    let mut secrets = vec![COMPOSE_FILE.to_owned()];
    if parameters.environment_sha256.is_some() {
        secrets.push(ENVIRONMENT_FILE.to_owned());
    }
    let encoded = serde_json::to_value(&parameters).map_err(|_| Error::Unreadable)?;
    let job = queued(
        wanted(
            (device, WorkType::CatalogueOverrideApply),
            encoded,
            secrets,
            OVERRIDE_APPLY_SECONDS,
        ),
        now,
    );
    let sealed = application_apply::seal(vault, job.id, device, &files)?;
    if !store::application_files::bind_fresh(conn, parameters.application, device).await? {
        return Err(Error::Invalid(
            "the Catalogue override requires a fresh application identity",
        ));
    }
    store::insert(conn, &job, None).await?;
    store::history::binding::stamp(conn, &job, (parameters.application, device)).await?;
    for (purpose, value) in sealed {
        store::application_files::insert(conn, job.id, purpose, &value).await?;
    }
    application_apply::watch::keep(conn, job.id, &published).await?;
    Ok(job)
}

fn wanted(
    (device, kind): (DeviceId, WorkType),
    parameters: serde_json::Value,
    secrets: Vec<String>,
    seconds: u64,
) -> NewJob {
    NewJob {
        work_type: kind,
        kind: WorkKind::Host,
        os: Some(WorkOs::Linux),
        architecture: None,
        project: None,
        target: Target::Host,
        limits: Limits {
            seconds,
            idle_seconds: 1,
            memory_bytes: 1,
            disk_bytes: 1,
            orphan_seconds: 1,
        },
        secrets,
        parameters,
        machine: Some(device),
    }
}

pub(in crate::work) async fn apply_status(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::CatalogueOverrideApply).await
}
