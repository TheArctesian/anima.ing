//! A checked managed Compose job that can join a caller's transaction.

use chrono::{DateTime, Utc};
use compose_rules::published::Published;
use daemon_core::wire::ApplicationApply;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ApplicationFiles, application_files, checked, hash, seal, wanted, watch};
use crate::work::jobs::{
    Asker, Error, Job, hosting, queued,
    repository_source::{self, RepositoryApply},
    store, trail,
};
use crate::{
    fleet::{credentials::Vault, events::ActorKind},
    ids::DeviceId,
};

pub(crate) struct PreparedApplicationApply {
    job: Job,
    application: Uuid,
    device: DeviceId,
    sealed: Vec<(&'static str, Vec<u8>)>,
    published: Published,
}

pub(crate) async fn prepare_application_apply(
    vault: &Vault,
    (application, device, pull, keep): (Uuid, DeviceId, bool, bool),
    files: ApplicationFiles,
    now: DateTime<Utc>,
) -> Result<PreparedApplicationApply, Error> {
    if application.is_nil() {
        return Err(Error::Invalid("the application must have an identifier"));
    }
    let (files, published) = checked(files).await?;
    let parameters = ApplicationApply {
        application,
        file_sha256: hash(&files.compose),
        environment_sha256: files.environment.as_ref().map(hash),
        pull,
        keep: u8::from(keep),
    };
    let job = queued(wanted(device, &parameters)?, now);
    let sealed = seal(vault, job.id, device, &files)?;
    Ok(PreparedApplicationApply {
        job,
        application,
        device,
        sealed,
        published,
    })
}

impl PreparedApplicationApply {
    pub(crate) async fn enqueue_in(
        self,
        conn: &mut PgConnection,
        asker: Asker,
        now: DateTime<Utc>,
    ) -> Result<Job, Error> {
        self.enqueue_with_source(conn, (asker, None), now).await
    }

    pub(super) async fn enqueue_with_source(
        self,
        conn: &mut PgConnection,
        (asker, source): (Asker, Option<RepositoryApply<'_>>),
        now: DateTime<Utc>,
    ) -> Result<Job, Error> {
        let Self {
            job,
            application,
            device,
            sealed,
            published,
        } = self;
        hosting::admit(conn, &job, &asker.0, now).await?;
        // The hub only updates an application that is still installed: never one removed.
        if asker.0.actor.kind() == ActorKind::Hub
            && !application_files::bound(conn, application, device).await?
        {
            return Err(Error::Invalid("the application was removed"));
        }
        if !application_files::bind(conn, application, device).await? {
            return Err(Error::Invalid("the application belongs to another machine"));
        }
        store::insert(conn, &job, None).await?;
        store::history::binding::stamp(conn, &job, (application, device)).await?;
        store::configuration::stamp(conn, &job, (application, device)).await?;
        if repository_source::ENABLED
            && let Some(source) = source
        {
            repository_source::stamp(conn, job.id, device, source).await?;
        }
        for (purpose, sealed) in sealed {
            application_files::insert(conn, job.id, purpose, &sealed).await?;
        }
        watch::keep(conn, job.id, &published).await?;
        trail::queued(conn, &job, asker, now).await?;
        Ok(job)
    }
}
