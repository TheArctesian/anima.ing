//! The removal of a managed application from its machine (task H6; HOST-002, HOST-014; K10 Section
//! 6.4.8). Only an operator session queues it: with `volumes` it deletes data (OD-HOST-16).
use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Result, SimpleObject};
use daemon_core::wire::{ApplicationRemove, Freed};
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::operator_only,
        events::{ActorKind, Bus, ClientAddr},
    },
    ids::JobId,
    work::jobs::{self, Job, Queue},
};

#[derive(InputObject)]
pub(super) struct ApplicationRemoveInput {
    application_id: ID,
    /// Also delete the named volumes and the bind folders of the application. The machine refuses
    /// it unless its setting "The hub may delete volumes" is on.
    #[graphql(default = false)]
    volumes: bool,
    /// Also remove the images that were pulled for the application and that no container uses.
    #[graphql(default = false)]
    images: bool,
}

/// The count and the bytes that the engine says it freed; 0 bytes when it does not say.
#[derive(SimpleObject)]
pub(super) struct RemovedCount {
    count: i32,
    /// A number of bytes, as each size in K1.
    bytes: f64,
}

/// What a removal that ended well took away; a member is null when the removal did not name it.
#[derive(SimpleObject)]
pub(super) struct RemovedParts {
    containers: RemovedCount,
    networks: RemovedCount,
    volumes: Option<RemovedCount>,
    images: Option<RemovedCount>,
}

#[derive(SimpleObject)]
pub(super) struct ApplicationRemoveRequest {
    id: ID,
    application_id: ID,
    device_id: ID,
    state: String,
    reason: Option<String>,
    volumes: bool,
    images: bool,
    removed: Option<RemovedParts>,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "K1 gives each size as Float; the result checks keep it at most 2^53"
)]
pub(super) fn counted(freed: Freed) -> RemovedCount {
    RemovedCount {
        count: i32::try_from(freed.count).unwrap_or(i32::MAX),
        bytes: freed.bytes as f64,
    }
}

impl TryFrom<Job> for ApplicationRemoveRequest {
    type Error = jobs::Error;

    fn try_from(job: Job) -> std::result::Result<Self, Self::Error> {
        let parameters: ApplicationRemove =
            serde_json::from_value(job.asked.parameters).map_err(|_| jobs::Error::Unreadable)?;
        let device = job.asked.machine.ok_or(jobs::Error::Unreadable)?;
        let removed = job
            .result
            .and_then(|result| result.removed)
            .map(|parts| RemovedParts {
                containers: counted(parts.containers),
                networks: counted(parts.networks),
                volumes: parts.volumes.filter(|_| parameters.volumes).map(counted),
                images: parts.images.map(counted),
            });
        Ok(Self {
            id: ID(job.id.to_string()),
            application_id: ID(parameters.application.to_string()),
            device_id: ID(device.to_string()),
            state: job.state.as_str().to_owned(),
            reason: job.reason,
            volumes: parameters.volumes,
            images: parameters.images,
            removed,
        })
    }
}

pub(super) async fn queue(
    ctx: &Context<'_>,
    input: ApplicationRemoveInput,
) -> Result<ApplicationRemoveRequest> {
    let identity = operator_only(ctx, "queueApplicationRemove")?;
    let operator = identity
        .operator()
        .filter(|operator| operator.actor.kind() == ActorKind::User)
        .ok_or_else(|| coded("An operator session is required.", ErrorCode::Forbidden))?;
    let application = input
        .application_id
        .parse::<Uuid>()
        .ok()
        .filter(|id| !id.is_nil())
        .ok_or_else(|| bad("applicationId", "Enter a valid application ID."))?;
    let removal = ApplicationRemove {
        application,
        volumes: input.volumes,
        images: input.images,
    };
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    jobs::enqueue_application_remove(queue, &removal, ((operator.clone(), client), now))
        .await
        .map_err(|error| match error {
            jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
            error => internal(error),
        })?
        .try_into()
        .map_err(internal)
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<ApplicationRemoveRequest>> {
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid removal ID."))?;
    jobs::application_remove(pool(ctx)?, id)
        .await
        .map_err(internal)?
        .map(TryInto::try_into)
        .transpose()
        .map_err(internal)
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
