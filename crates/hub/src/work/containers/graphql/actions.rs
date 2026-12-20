//! Queue an exact Docker action through the work route.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Object, Result, SimpleObject};
use daemon_core::wire::{ContainerAction, ContainerVerb};

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, Identity, Scope},
        events::{Bus, ClientAddr},
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, Job, Queue},
};

#[derive(Clone, Copy, Enum, PartialEq, Eq)]
pub(super) enum ContainerActionVerb {
    Start,
    Stop,
    Restart,
}

impl From<ContainerActionVerb> for ContainerVerb {
    fn from(verb: ContainerActionVerb) -> Self {
        match verb {
            ContainerActionVerb::Start => Self::Start,
            ContainerActionVerb::Stop => Self::Stop,
            ContainerActionVerb::Restart => Self::Restart,
        }
    }
}

#[derive(InputObject)]
pub(super) struct ContainerActionInput {
    device_id: ID,
    container_id: String,
    action: ContainerActionVerb,
}

#[derive(SimpleObject)]
pub(super) struct ContainerActionRequest {
    id: ID,
    state: String,
    reason: Option<String>,
}

impl From<Job> for ContainerActionRequest {
    fn from(job: Job) -> Self {
        Self {
            id: ID(job.id.to_string()),
            state: job.state.as_str().into(),
            reason: job.reason,
        }
    }
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<ContainerActionRequest>> {
    let id: JobId = id
        .parse()
        .map_err(|_| bad("id", "Choose a valid action ID."))?;
    jobs::container_action(pool(ctx)?, id)
        .await
        .map(|action| action.map(Into::into))
        .map_err(internal)
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "ContainerActionsMutation")]
impl Mutation {
    /// Queue a managed Compose apply. Requires an operator login or browser session.
    #[graphql(guard = "Authenticated", complexity = "50 + child_complexity")]
    async fn queue_application_apply(
        &self,
        ctx: &Context<'_>,
        input: super::apply::ApplicationApplyInput,
    ) -> Result<super::apply::ApplicationApplyRequest> {
        super::apply::queue(ctx, input).await
    }

    /// Cancel a managed Compose apply that waits, or that pulls on a machine of K10 version 0.13:
    /// the machine changes nothing (K10 Section 6.4.6, HOST-070). The refusal says why the hub
    /// changed nothing; on an older machine only an apply that waits can be cancelled
    /// (`NOT_CANCELLABLE`). Null for an unknown apply ID. Requires a person login, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn cancel_application_apply(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<super::apply::ApplicationApplyCancel>> {
        super::apply::cancel(ctx, id).await
    }

    /// Queue the way back of a managed application to the images of its kept version (HOST-032).
    /// It does not bring back data. Requires a write credential.
    #[graphql(guard = "Authenticated")]
    async fn queue_application_back(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
    ) -> Result<super::back::ApplicationBackRequest> {
        super::back::queue(ctx, application_id).await
    }

    /// Queue the removal of a managed application on the machine it is bound to. Requires an
    /// operator login or browser session.
    #[graphql(guard = "Authenticated")]
    async fn queue_application_remove(
        &self,
        ctx: &Context<'_>,
        input: super::removal::ApplicationRemoveInput,
    ) -> Result<super::removal::ApplicationRemoveRequest> {
        super::removal::queue(ctx, input).await
    }

    /// Queue the clean-up of a machine: its stopped containers, unused networks and unused images
    /// (HOST-023). Requires an operator login or browser session; never an API key.
    #[graphql(guard = "Authenticated")]
    async fn queue_docker_prune(
        &self,
        ctx: &Context<'_>,
        input: super::prune::DockerPruneInput,
    ) -> Result<super::prune::DockerPruneRequest> {
        super::prune::queue(ctx, input).await
    }

    /// Queue an up, stop or restart of a Compose project adopted at the machine. A login, a
    /// browser session or the `anima` command only (R-823).
    #[graphql(guard = "Authenticated")]
    async fn queue_adopted_apply(
        &self,
        ctx: &Context<'_>,
        input: super::adopted::AdoptedApplyInput,
    ) -> Result<super::adopted::AdoptedApplyRequest> {
        super::adopted::queue(ctx, input).await
    }

    /// Queue a start, stop or restart by full Docker ID on one named device.
    #[graphql(guard = "Authenticated")]
    async fn queue_container_action(
        &self,
        ctx: &Context<'_>,
        input: ContainerActionInput,
    ) -> Result<ContainerActionRequest> {
        let identity = schema_dependency::<Identity>(ctx)?;
        let operator = identity
            .operator()
            .filter(|_| identity.scope() == Scope::Write)
            .ok_or_else(|| {
                coded(
                    "A write credential is required to queue a container action.",
                    ErrorCode::Forbidden,
                )
            })?;
        let device: DeviceId = input
            .device_id
            .parse()
            .map_err(|_| bad("deviceId", "Choose a valid device."))?;
        let action = ContainerAction {
            container: input.container_id,
            action: input.action.into(),
        };
        if !action.full_id() {
            return Err(bad(
                "containerId",
                "Enter the full 64-digit Docker container ID.",
            ));
        }
        let queue = Queue {
            db: pool(ctx)?,
            bus: schema_dependency::<Bus>(ctx)?,
        };
        let client = *schema_dependency::<ClientAddr>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        jobs::enqueue_container_action(queue, (device, &action), (operator.clone(), client), now)
            .await
            .map(Into::into)
            .map_err(|error| match error {
                jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
                error => internal(error),
            })
    }
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
