#![expect(
    clippy::unused_async_trait_impl,
    reason = "the Enum derive of async-graphql writes an async resolve with no await"
)]
//! The clean-up of a machine (task H11; HOST-023; K10 Section 6.4.10; OD-HOST-69). Only an operator
//! session queues it, never an API key or an MCP tool (K10 Section 6.4.12). There is no volume
//! member: a volume goes only with its application.
use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Result, SimpleObject};
use daemon_core::wire::{DockerPrune, PruneMember};

use super::removal::{RemovedCount, counted};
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

/// What a clean-up removes (K10 Section 6.4.10). CONTAINERS: the stopped containers of the
/// applications that Anima installed. NETWORKS: the networks of such an application that no
/// container uses. IMAGES: the images pulled for an application that no container uses. With the
/// setting "All containers" of the machine on, each means what the prune of Docker removes. None
/// takes an image that a kept version holds, a protected name or an adopted project.
#[derive(Enum, Clone, Copy, PartialEq, Eq)]
#[graphql(name = "DockerPruneMember")]
pub(super) enum Member {
    Containers,
    Images,
    Networks,
}

impl From<Member> for PruneMember {
    fn from(member: Member) -> Self {
        match member {
            Member::Containers => Self::Containers,
            Member::Images => Self::Images,
            Member::Networks => Self::Networks,
        }
    }
}

impl From<PruneMember> for Member {
    fn from(member: PruneMember) -> Self {
        match member {
            PruneMember::Containers => Self::Containers,
            PruneMember::Images => Self::Images,
            PruneMember::Networks => Self::Networks,
        }
    }
}

#[derive(InputObject)]
pub(super) struct DockerPruneInput {
    device_id: ID,
    /// At least one member, each one time.
    what: Vec<Member>,
}

/// What a clean-up that ended well took away, as the machine says; a member is null when the
/// clean-up did not name it or the machine gave no count.
#[derive(SimpleObject)]
pub(super) struct PrunedParts {
    containers: Option<RemovedCount>,
    networks: Option<RemovedCount>,
    images: Option<RemovedCount>,
}

#[derive(SimpleObject)]
pub(super) struct DockerPruneRequest {
    id: ID,
    device_id: ID,
    state: String,
    reason: Option<String>,
    what: Vec<Member>,
    removed: Option<PrunedParts>,
}

impl TryFrom<Job> for DockerPruneRequest {
    type Error = jobs::Error;

    fn try_from(job: Job) -> std::result::Result<Self, Self::Error> {
        let parameters: DockerPrune =
            serde_json::from_value(job.asked.parameters).map_err(|_| jobs::Error::Unreadable)?;
        let device = job.asked.machine.ok_or(jobs::Error::Unreadable)?;
        let named = |member| parameters.what.contains(&member);
        let removed = job
            .result
            .and_then(|result| result.removed)
            .map(|parts| PrunedParts {
                containers: named(PruneMember::Containers).then(|| counted(parts.containers)),
                networks: named(PruneMember::Networks).then(|| counted(parts.networks)),
                images: parts
                    .images
                    .filter(|_| named(PruneMember::Images))
                    .map(counted),
            });
        Ok(Self {
            id: ID(job.id.to_string()),
            device_id: ID(device.to_string()),
            state: job.state.as_str().to_owned(),
            reason: job.reason,
            what: parameters.what.into_iter().map(Into::into).collect(),
            removed,
        })
    }
}

pub(super) async fn queue(
    ctx: &Context<'_>,
    input: DockerPruneInput,
) -> Result<DockerPruneRequest> {
    let identity = operator_only(ctx, "queueDockerPrune")?;
    let operator = identity
        .operator()
        .filter(|operator| operator.actor.kind() == ActorKind::User)
        .ok_or_else(|| coded("An operator session is required.", ErrorCode::Forbidden))?;
    let device: DeviceId = input
        .device_id
        .parse()
        .map_err(|_| bad("deviceId", "Choose a valid device."))?;
    let prune = DockerPrune {
        what: input.what.into_iter().map(Into::into).collect(),
    };
    if !prune.is_sound() {
        return Err(bad(
            "what",
            "Choose containers, images or networks, each one time.",
        ));
    }
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    jobs::enqueue_docker_prune(queue, (device, &prune), ((operator.clone(), client), now))
        .await
        .map_err(|error| match error {
            jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
            error => internal(error),
        })?
        .try_into()
        .map_err(internal)
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<DockerPruneRequest>> {
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid clean-up ID."))?;
    jobs::docker_prune(pool(ctx)?, id)
        .await
        .map_err(internal)?
        .map(TryInto::try_into)
        .transpose()
        .map_err(internal)
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
