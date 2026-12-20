//! Queue a managed Compose apply and release its exact encrypted inputs once to its holder.
use chrono::{DateTime, TimeDelta, Utc};
use compose_rules::published::Published;
use daemon_core::wire::{
    ApplicationApply, COMPOSE_FILE, ENVIRONMENT_FILE, Limits, SecretRequest, WorkKind, WorkOs,
    WorkType,
};
use sha2::{Digest as _, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    clock::Clock,
    fleet::{
        credentials::{Sealed, Secret, Vault},
        events::{ActorKind, ClientAddr, Operator, TokenKind},
    },
    ids::{DeviceId, JobId},
};

use super::{
    Asker, Error, Job, NewJob, Queue, State, Target, ended, repository_source::RepositoryApply,
    store, trail,
};
use store::application_files;

pub(super) mod failed;
mod prepare;
pub(crate) use prepare::prepare_application_apply;
pub(super) mod watch;

const APPLY_SECONDS: u64 = 1800;

/// Plaintext from the operator. The caller never keeps a copy in the job or an audit record.
pub struct ApplicationFiles {
    pub compose: Secret,
    pub environment: Option<Secret>,
}

/// The plaintext for one successful release, with the deadline of the held attempt.
pub struct ReleasedApplicationFile {
    pub value: Secret,
    pub expires_at: DateTime<Utc>,
}

/// Queue a signed-in operator's files for the named application and device.
/// The application binding, queue entry and encrypted files commit together.
///
/// # Errors
/// Wrong actor, impermissible files, conflicting target, or storage failure.
pub async fn enqueue_application_apply(
    (queue, vault): (Queue<'_>, &Vault),
    (application, device, pull, keep): (Uuid, DeviceId, bool, bool),
    files: ApplicationFiles,
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    operator(&asker)?;
    enqueue(
        (queue, vault),
        (application, device, pull, keep),
        (files, None),
        (asker, now),
    )
    .await
}

/// As [`enqueue_application_apply`], in the caller's transaction: the caller writes what goes
/// with the apply, such as the record of a catalogue install, and commits both or neither.
///
/// # Errors
/// As [`enqueue_application_apply`]; the caller rolls back.
pub async fn enqueue_application_apply_in(
    (conn, vault): (&mut PgConnection, &Vault),
    target: (Uuid, DeviceId, bool, bool),
    files: ApplicationFiles,
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    operator(&asker)?;
    let prepared = prepare_application_apply(vault, target, files, now).await?;
    prepared.enqueue_with_source(conn, (asker, None), now).await
}

/// Queue bytes selected and fetched by Projects. An absent asker denotes the existing AUTO poller.
pub(in crate::work) async fn enqueue_repository_apply(
    queue: (Queue<'_>, &Vault),
    target: (Uuid, DeviceId, bool, bool),
    files: (ApplicationFiles, Option<RepositoryApply<'_>>),
    (asker, now): (Option<Asker>, DateTime<Utc>),
) -> Result<Job, Error> {
    if let Some(asker) = &asker {
        operator(asker)?;
    }
    let asker = asker.unwrap_or_else(|| (Operator::hub(), trail::HUB_ADDRESS));
    enqueue(queue, target, files, (asker, now)).await
}

fn operator(asker: &Asker) -> Result<(), Error> {
    let actor = &asker.0.actor;
    if actor.kind() != ActorKind::User
        || !matches!(actor.token(), Some(TokenKind::Login | TokenKind::Browser))
    {
        return Err(Error::Invalid(
            "a Compose file requires an operator session",
        ));
    }
    Ok(())
}

/// Whether `application` is bound to `device`: `false` once a removal of it ended well.
///
/// # Errors
/// A storage failure.
pub async fn application_bound(
    db: &PgPool,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    let mut conn = db.acquire().await?;
    application_files::bound(&mut conn, application, device).await
}

/// Check that an installed application's existing machine binding holds through this transaction.
///
/// # Errors
/// A storage failure.
pub(in crate::work) async fn lock_application_binding(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    application_files::bound_locked(conn, application, device).await
}

async fn enqueue(
    (queue, vault): (Queue<'_>, &Vault),
    (application, device, pull, keep): (Uuid, DeviceId, bool, bool),
    (files, source): (ApplicationFiles, Option<RepositoryApply<'_>>),
    (asker, now): (Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    let prepared =
        prepare_application_apply(vault, (application, device, pull, keep), files, now).await?;
    let mut tx = queue.db.begin().await?;
    let outcome = prepared
        .enqueue_with_source(&mut tx, (asker, source), now)
        .await;
    ended(tx, outcome).await
}

pub(in crate::work::jobs) async fn checked(
    files: ApplicationFiles,
) -> Result<(ApplicationFiles, Published), Error> {
    let compose_len = files.compose.expose().len();
    let environment_len = files
        .environment
        .as_ref()
        .map_or(0, |file| file.expose().len());
    if compose_len > compose_rules::LARGEST_FILE
        || environment_len > compose_rules::LARGEST_ENVIRONMENT
    {
        return Err(Error::Invalid(
            "the application files exceed their size limit",
        ));
    }
    tokio::task::spawn_blocking(move || {
        let compose = utf8(&files.compose)?;
        let environment = files
            .environment
            .as_ref()
            .map(utf8)
            .transpose()?
            .unwrap_or_default();
        let published = compose_rules::published(compose, environment)
            .map_err(|_| Error::Invalid("the application files break a Compose rule"))?;
        Ok((files, published))
    })
    .await
    .map_err(|_| Error::Unreadable)?
}

fn utf8(value: &Secret) -> Result<&str, Error> {
    std::str::from_utf8(value.expose())
        .map_err(|_| Error::Invalid("an application file must be UTF-8"))
}

pub(in crate::work::jobs) fn hash(value: &Secret) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(64);
    for byte in Sha256::digest(value.expose()) {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

fn wanted(device: DeviceId, parameters: &ApplicationApply) -> Result<NewJob, Error> {
    let mut secrets = vec![COMPOSE_FILE.to_owned()];
    if parameters.environment_sha256.is_some() {
        secrets.push(ENVIRONMENT_FILE.to_owned());
    }
    Ok(NewJob {
        work_type: WorkType::ApplicationApply,
        kind: WorkKind::Host,
        os: Some(WorkOs::Linux),
        architecture: None,
        project: None,
        target: Target::Host,
        parameters: serde_json::to_value(parameters).map_err(|_| Error::Unreadable)?,
        secrets,
        limits: Limits {
            seconds: APPLY_SECONDS,
            idle_seconds: 1,
            memory_bytes: 1,
            disk_bytes: 1,
            orphan_seconds: 1,
        },
        machine: Some(device),
    })
}

pub(in crate::work::jobs) fn seal(
    vault: &Vault,
    job: JobId,
    device: DeviceId,
    files: &ApplicationFiles,
) -> Result<Vec<(&'static str, Vec<u8>)>, Error> {
    let required = std::iter::once((COMPOSE_FILE, &files.compose));
    let optional = files
        .environment
        .as_ref()
        .map(|file| (ENVIRONMENT_FILE, file));
    required
        .chain(optional)
        .map(|(purpose, file)| {
            vault
                .seal(file, &context(job, device, purpose))
                .map(|sealed| (purpose, sealed.to_bytes()))
                .map_err(|_| Error::Unreadable)
        })
        .collect()
}

fn context(job: JobId, device: DeviceId, purpose: &str) -> Vec<u8> {
    format!("jobs.application_files:{job}:{device}:{purpose}").into_bytes()
}

/// Whether this exact job's file release must lock the device's current K8 credential.
pub(crate) async fn catalogue_file_requires_enrollment(
    conn: &mut PgConnection,
    device: DeviceId,
    request: &SecretRequest,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM jobs.jobs WHERE id = $1 AND machine_id = $2 AND device_id = $2
                        AND work_type = 'catalogue_override_apply' AND attempt = $3
                        AND state IN ('preparing', 'running') AND stop_reason IS NULL
                        AND $4 = ANY(secrets))",
    )
    .bind(JobId::from(request.id))
    .bind(device)
    .bind(i64::from(request.attempt))
    .bind(&request.purpose)
    .fetch_one(conn)
    .await?)
}

/// Consume one declared input of the authenticated daemon's current apply.
/// The caller commits only while the returned release deadline is still current.
pub(crate) async fn take_application_file(
    conn: &mut PgConnection,
    (vault, clock): (&Vault, &dyn Clock),
    (device, client, enrollment): (DeviceId, ClientAddr, Option<DateTime<Utc>>),
    request: &SecretRequest,
) -> Result<Option<ReleasedApplicationFile>, Error> {
    if !matches!(request.purpose.as_str(), COMPOSE_FILE | ENVIRONMENT_FILE) {
        return Ok(None);
    }
    let id = JobId::from(request.id);
    let Some(job) = store::job_locked(conn, id).await? else {
        return Ok(None);
    };
    if !matches!(
        job.asked.work_type,
        WorkType::ApplicationApply | WorkType::CatalogueOverrideApply
    ) || job.asked.machine != Some(device)
        || job.holder != Some(device)
        || job.attempt != request.attempt
        || job.stop.is_some()
        || !matches!(job.state, State::Preparing | State::Running)
        || !job.asked.secrets.contains(&request.purpose)
    {
        return Ok(None);
    }
    let now = clock.now();
    let Some(lease) = expires(&job, now) else {
        return Ok(None);
    };
    let (application, expires_at) = if job.asked.work_type == WorkType::CatalogueOverrideApply {
        let Some(enrollment) = enrollment.filter(|end| now < *end) else {
            return Ok(None);
        };
        let Some((application, deadline)) =
            super::catalogue_overrides::locks_file(conn, &job, now).await?
        else {
            return Ok(None);
        };
        (application, deadline.min(lease).min(enrollment))
    } else {
        let parameters: ApplicationApply =
            serde_json::from_value(job.asked.parameters.clone()).map_err(|_| Error::Unreadable)?;
        (parameters.application, lease)
    };
    if !application_files::bound(conn, application, device).await? || clock.now() >= expires_at {
        return Ok(None);
    }
    let Some(sealed) = application_files::take(conn, id, &request.purpose).await? else {
        return Ok(None);
    };
    let sealed = Sealed::from_bytes(&sealed).map_err(|_| Error::Unreadable)?;
    let value = vault
        .open(&sealed, &context(id, device, &request.purpose))
        .map_err(|_| Error::Unreadable)?;
    let now = clock.now();
    trail::secret_released(conn, &job, (&request.purpose, device), (client, now)).await?;
    Ok(Some(ReleasedApplicationFile { value, expires_at }))
}

fn expires(job: &Job, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let limit = TimeDelta::seconds(i64::try_from(job.asked.limits.seconds).ok()?);
    let deadline = job.claimed_at?.checked_add_signed(limit)?;
    let expires = job.lease_ends_at?.min(deadline);
    (now < expires).then_some(expires)
}
