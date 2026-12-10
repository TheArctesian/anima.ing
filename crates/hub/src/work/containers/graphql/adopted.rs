//! Adopted Compose projects in K1 (task H16; HOST-031, R-211, OD-NEW-h16adopt; K10 Sections 6.4.7
//! and 7): the queue and the status of `adopted_apply`, and the mark of each container whose
//! project the machine reports as adopted. The machine adopts; the hub never does.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Result, SimpleObject};
use daemon_core::wire::{AdoptedApply, AdoptedList, AdoptedVerb};
use sqlx::PgPool;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::operator_only,
        events::{ActorKind, Bus, ClientAddr},
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, Job, Queue},
};

use super::Container;

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum AdoptedAction {
    Up,
    Stop,
    Restart,
}

impl From<AdoptedAction> for AdoptedVerb {
    fn from(action: AdoptedAction) -> Self {
        match action {
            AdoptedAction::Up => Self::Up,
            AdoptedAction::Stop => Self::Stop,
            AdoptedAction::Restart => Self::Restart,
        }
    }
}

impl From<AdoptedVerb> for AdoptedAction {
    fn from(verb: AdoptedVerb) -> Self {
        match verb {
            AdoptedVerb::Up => Self::Up,
            AdoptedVerb::Stop => Self::Stop,
            AdoptedVerb::Restart => Self::Restart,
        }
    }
}

#[derive(InputObject)]
pub(super) struct AdoptedApplyInput {
    device_id: ID,
    /// A Compose project name; never one that starts with anima-.
    project: String,
    action: AdoptedAction,
    /// Gets the newest images (R-232). Allowed only with UP.
    #[graphql(default = false)]
    pull: bool,
}

#[derive(SimpleObject)]
pub(super) struct AdoptedApplyRequest {
    id: ID,
    device_id: ID,
    project: String,
    action: AdoptedAction,
    pull: bool,
    state: String,
    reason: Option<String>,
    health: Option<String>,
}

impl TryFrom<Job> for AdoptedApplyRequest {
    type Error = jobs::Error;

    fn try_from(job: Job) -> std::result::Result<Self, Self::Error> {
        let work: AdoptedApply =
            serde_json::from_value(job.asked.parameters).map_err(|_| jobs::Error::Unreadable)?;
        let device = job.asked.machine.ok_or(jobs::Error::Unreadable)?;
        let health = job
            .result
            .and_then(|result| result.health)
            .and_then(|health| serde_json::to_value(health).ok())
            .and_then(|health| health.as_str().map(str::to_owned));
        Ok(Self {
            id: ID(job.id.to_string()),
            device_id: ID(device.to_string()),
            project: work.project,
            action: work.action.into(),
            pull: work.pull,
            state: job.state.as_str().to_owned(),
            reason: job.reason,
            health,
        })
    }
}

pub(super) async fn queue(
    ctx: &Context<'_>,
    input: AdoptedApplyInput,
) -> Result<AdoptedApplyRequest> {
    let identity = operator_only(ctx, "queueAdoptedApply")?;
    let operator = identity
        .operator()
        .filter(|operator| operator.actor.kind() == ActorKind::User)
        .ok_or_else(|| coded("An operator session is required.", ErrorCode::Forbidden))?;
    let device = input
        .device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "Enter a valid device ID."))?;
    let work = AdoptedApply {
        project: input.project,
        action: input.action.into(),
        pull: input.pull,
    };
    if work.pull && work.action != AdoptedVerb::Up {
        return Err(bad("pull", "Get the newest images only with Up."));
    }
    if !work.permitted() {
        return Err(bad(
            "project",
            "Enter the name of a Compose project that Anima did not install.",
        ));
    }
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    jobs::enqueue_adopted_apply(queue, (device, &work), ((operator.clone(), client), now))
        .await
        .map_err(|error| match error {
            jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
            error => internal(error),
        })?
        .try_into()
        .map_err(internal)
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<AdoptedApplyRequest>> {
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid adopted apply ID."))?;
    jobs::adopted_apply(pool(ctx)?, id)
        .await
        .map_err(internal)?
        .map(TryInto::try_into)
        .transpose()
        .map_err(internal)
}

/// Mark each container of a Compose project with what the machine last reported.
pub(super) async fn mark(
    db: &PgPool,
    device: DeviceId,
    containers: &mut [Container],
) -> Result<()> {
    let list = jobs::adopted_list(db, device).await.map_err(internal)?;
    for container in containers {
        apply_mark(list.as_ref(), container);
    }
    Ok(())
}

/// In the list: adopted. Not in a complete list: not adopted. Else not known (K10 Section 7).
pub(super) fn apply_mark(list: Option<&AdoptedList>, container: &mut Container) {
    let (Some(list), Some(project)) = (list, container.compose_project.as_deref()) else {
        return;
    };
    if let Some(adopted) = list.project(project) {
        container.compose_adopted = Some(true);
        container.adopted_working_dir = Some(adopted.folder.clone());
        container.adopted_files.clone_from(&adopted.files);
    } else if list.complete {
        container.compose_adopted = Some(false);
    }
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
