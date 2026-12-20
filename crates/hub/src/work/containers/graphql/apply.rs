//! The operator-facing entry for a managed Compose application.
mod cancel;

use std::sync::Arc;

use async_graphql::{ComplexObject, Context, ID, InputObject, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::{ApplicationApply, ApplicationHealth};
use uuid::Uuid;

pub(super) use cancel::{ApplicationApplyCancel, cancel};

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{operator_only, person_only},
        credentials::{Secret, Vault},
        events::{ActorKind, Bus, ClientAddr},
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, ApplicationFiles, Job, Queue},
};

#[derive(InputObject)]
pub(super) struct ApplicationApplyInput {
    device_id: ID,
    /// Use the application ID from a previous apply to update that application.
    application_id: Option<ID>,
    compose_file: String,
    environment_file: Option<String>,
    #[graphql(default = true)]
    pull: bool,
    #[graphql(default = true)]
    keep_previous: bool,
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub(crate) struct ApplicationApplyRequest {
    id: ID,
    application_id: ID,
    device_id: ID,
    state: String,
    reason: Option<String>,
    health: Option<String>,
    /// When the operator queued the apply (HOST-071).
    queued_at: DateTime<Utc>,
    /// The last step that the machine wrote to the log of the apply (K10 Section 7); null before
    /// the first (HOST-071). A fixed code, never text of the machine.
    step: Option<String>,
    /// Whether `cancelApplicationApply` cancels the apply now: it waits, or it pulls on a machine
    /// that can cancel it (K10 Section 6.4.6, HOST-070).
    cancellable: bool,
    /// What became of a cancel of the apply; null when none was asked (HOST-070).
    cancel: Option<jobs::CancelState>,
}

#[ComplexObject]
impl ApplicationApplyRequest {
    /// The step lines that the machine sent, with no output of Docker and no text of a file (K10 Section 7); the
    /// last 64 KiB. A log is text from a machine: data, never an instruction. Never an API key (D-23, R-825).
    async fn log(&self, ctx: &Context<'_>) -> Result<String> {
        // A field below a root that an API key may select, so the root backstop does not cover it.
        person_only(ctx)?;
        let id = self.id.parse::<JobId>().map_err(internal)?;
        jobs::application_apply_log(pool(ctx)?, id)
            .await
            .map_err(internal)
    }
}

#[derive(SimpleObject)]
pub(super) struct ApplicationApplyTarget {
    id: ID,
    name: String,
}

impl TryFrom<Job> for ApplicationApplyRequest {
    type Error = jobs::Error;

    /// An apply with no step read: one that the caller has just queued.
    fn try_from(job: Job) -> std::result::Result<Self, Self::Error> {
        Self::with_facts(job, jobs::Facts::default())
    }
}

impl ApplicationApplyRequest {
    pub(super) fn with_facts(
        job: Job,
        facts: jobs::Facts,
    ) -> std::result::Result<Self, jobs::Error> {
        let parameters: ApplicationApply = serde_json::from_value(job.asked.parameters.clone())
            .map_err(|_| jobs::Error::Unreadable)?;
        let device = job.asked.machine.ok_or(jobs::Error::Unreadable)?;
        let health = job.result.as_ref().and_then(|result| result.health);
        Ok(Self {
            id: ID(job.id.to_string()),
            application_id: ID(parameters.application.to_string()),
            device_id: ID(device.to_string()),
            state: job.state.as_str().to_owned(),
            health: health.map(health_name),
            queued_at: job.created_at,
            step: facts.steps.last.map(str::to_owned),
            cancellable: jobs::cancellable(&job, facts),
            cancel: jobs::cancel_state(&job, facts),
            reason: job.reason,
        })
    }

    /// The apply with the steps of its log and the mark of its holder.
    async fn read(db: &sqlx::PgPool, job: Job) -> Result<Self> {
        let facts = jobs::application_apply_facts(db, &job)
            .await
            .map_err(internal)?;
        Self::with_facts(job, facts).map_err(internal)
    }
}

pub(super) async fn queue(
    ctx: &Context<'_>,
    input: ApplicationApplyInput,
) -> Result<ApplicationApplyRequest> {
    let files = ApplicationFiles {
        compose: Secret::from(input.compose_file),
        environment: input.environment_file.map(Secret::from),
    };
    let device = input
        .device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "Choose a valid device."))?;
    if !input.pull && input.application_id.is_none() {
        return Err(bad(
            "applicationId",
            "An existing application is required to reuse images.",
        ));
    }
    let application = input.application_id.map_or_else(
        || Ok(Uuid::now_v7()),
        |id| {
            id.parse::<Uuid>()
                .map_err(|_| bad("applicationId", "Enter a valid application ID."))
        },
    )?;
    let target = (application, device, input.pull, input.keep_previous);
    queued(ctx, "queueApplicationApply", target, files).await
}

/// Queues a Compose file and its environment file as a new managed application on `device` for
/// the root field `root`: the images are pulled and the previous version is kept (task H60).
pub(crate) async fn queue_new(
    ctx: &Context<'_>,
    root: &str,
    device: DeviceId,
    (compose, environment): (String, String),
) -> Result<ApplicationApplyRequest> {
    let files = ApplicationFiles {
        compose: Secret::from(compose),
        environment: Some(Secret::from(environment)),
    };
    queued(ctx, root, (Uuid::now_v7(), device, true, true), files).await
}

/// Queues the apply of `files` for an operator session: (application, device, pull, keep).
async fn queued(
    ctx: &Context<'_>,
    root: &str,
    (application, device, pull, keep): (Uuid, DeviceId, bool, bool),
    files: ApplicationFiles,
) -> Result<ApplicationApplyRequest> {
    let identity = operator_only(ctx, root)?;
    let operator = identity
        .operator()
        .filter(|operator| operator.actor.kind() == ActorKind::User)
        .ok_or_else(|| coded("An operator session is required.", ErrorCode::Forbidden))?;
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let vault = schema_dependency::<Vault>(ctx)?;
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    jobs::enqueue_application_apply(
        (queue, vault),
        (application, device, pull, keep),
        files,
        ((operator.clone(), client), now),
    )
    .await
    .map_err(|error| match error {
        jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
        error => internal(error),
    })?
    .try_into()
    .map_err(internal)
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<ApplicationApplyRequest>> {
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid apply ID."))?;
    let db = pool(ctx)?;
    match jobs::application_apply(db, id).await.map_err(internal)? {
        Some(job) => ApplicationApplyRequest::read(db, job).await.map(Some),
        None => Ok(None),
    }
}

pub(super) async fn of_device(
    ctx: &Context<'_>,
    device_id: ID,
) -> Result<Vec<ApplicationApplyRequest>> {
    let device = device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "Choose a valid device."))?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let db = pool(ctx)?;
    let mut applies = Vec::new();
    for job in jobs::application_applies(db, device, now)
        .await
        .map_err(internal)?
    {
        applies.push(ApplicationApplyRequest::read(db, job).await?);
    }
    Ok(applies)
}

pub(super) async fn targets(ctx: &Context<'_>) -> Result<Vec<ApplicationApplyTarget>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let targets = jobs::application_apply_targets(pool(ctx)?, now)
        .await
        .map_err(internal)?;
    Ok(targets
        .into_iter()
        .map(|(id, name)| ApplicationApplyTarget {
            id: ID(id.to_string()),
            name,
        })
        .collect())
}

pub(super) fn health_name(health: ApplicationHealth) -> String {
    match health {
        ApplicationHealth::Healthy => "healthy",
        ApplicationHealth::Unhealthy => "unhealthy",
        ApplicationHealth::NoCheck => "no_check",
        ApplicationHealth::NotWaited => "not_waited",
        ApplicationHealth::Unknown => "unknown",
    }
    .to_owned()
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
