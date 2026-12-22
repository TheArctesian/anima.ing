//! The root queries of the containers of a device (K1; HOST-001, HOST-017 to HOST-022).
//! `containerLog` and `containerDetail` are closed to every API key: a log, a command or a label
//! can hold a secret (D-23, MCP-004).

mod actions;
mod adopted;
mod apply;
mod back;
mod compose_file;
mod disk;
pub(in crate::work) mod managed;
mod objects;
mod prune;
mod removal;
mod sentences;
mod skips;
mod usage;

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub use self::actions::Mutation;
pub(crate) use self::apply::{ApplicationApplyRequest, queue_new_in};
use self::compose_file::{FromDockerRun, TEXT_COMPLEXITY, off_the_runtime};
pub(super) use self::sentences::to_graphql;
pub use self::skips::{Mutation as SkipsMutation, Query as SkipsQuery};
use super::{
    Container, ContainerDetail, ContainerId, ContainerLog, ImageUpdate, LineCount, Network, Reach,
    Storage, Tail,
    compose_file::{Check, check, convert},
    detail, image_updates, list, log, networks, storage,
};
use crate::{
    api_errors::{FieldError, invalid, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, operator_only},
        credentials::Vault,
        targets::AddressPolicy,
    },
    ids::DeviceId,
    work::jobs,
};

#[derive(Default)]
pub struct Query;

/// What a read needs from the schema: the stores of a link, the device and the time.
fn asked<'a>(ctx: &Context<'a>, device_id: &ID) -> Result<(Reach<'a>, DeviceId, DateTime<Utc>)> {
    let device = device_id
        .parse::<DeviceId>()
        .map_err(|_| invalid(&[FieldError::new("deviceId", "That device id is not valid.")]))?;
    let reach = Reach {
        db: schema_dependency::<PgPool>(ctx)?,
        vault: schema_dependency::<Vault>(ctx)?,
        policy: schema_dependency::<AddressPolicy>(ctx)?,
    };
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    Ok((reach, device, now))
}

/// Merged into the root `Query`.
#[Object(name = "ContainersQuery")]
impl Query {
    /// The containers of a device, read now through the hub's SSH link (HOST-001).
    #[graphql(guard = "Authenticated")]
    async fn containers(&self, ctx: &Context<'_>, device_id: ID) -> Result<Vec<Container>> {
        let (reach, device, now) = asked(ctx, &device_id)?;
        let mut containers = list(reach, device, now).await.map_err(to_graphql)?;
        if ctx.look_ahead().field("actionsAvailable").exists()
            && jobs::container_actions_available(reach.db, device, now)
                .await
                .map_err(crate::api_errors::internal)?
        {
            for container in &mut containers {
                container.actions_available = true;
            }
        }
        if ctx.look_ahead().field("managedApplicationId").exists() {
            managed::mark(reach.db, device, &mut containers).await?;
        }
        let look = ctx.look_ahead();
        if look.field("use").exists() && !containers.is_empty() {
            usage::mark(reach.db, device, &mut containers, now).await?;
        }
        if [
            "composeAdopted",
            "composeAdoptedWorkingDir",
            "composeAdoptedFiles",
        ]
        .iter()
        .any(|field| look.field(field).exists())
        {
            adopted::mark(reach.db, device, &mut containers).await?;
        }
        Ok(containers)
    }

    /// The state of a queued container action. Null for an unknown action ID.
    #[graphql(guard = "Authenticated")]
    async fn container_action(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<actions::ContainerActionRequest>> {
        actions::status(ctx, id).await
    }

    /// The status of one managed Compose apply. Null for an unknown apply ID.
    #[graphql(guard = "Authenticated")]
    async fn application_apply(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<apply::ApplicationApplyRequest>> {
        apply::status(ctx, id).await
    }

    /// The managed Compose applies of one device that run, or that ended in the last 15 minutes, the newest first
    /// (HSE-025, R-825). At most 50.
    #[graphql(guard = "Authenticated")]
    async fn application_applies(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<Vec<apply::ApplicationApplyRequest>> {
        apply::of_device(ctx, device_id).await
    }

    /// The status of one way back of an application to its kept images. Null for an unknown ID.
    #[graphql(guard = "Authenticated")]
    async fn application_back(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<back::ApplicationBackRequest>> {
        back::status(ctx, id).await
    }

    /// The status of one `adopted_apply`. Null for an unknown ID. Open to each read credential.
    #[graphql(guard = "Authenticated")]
    async fn adopted_apply(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<adopted::AdoptedApplyRequest>> {
        adopted::status(ctx, id).await
    }

    /// The status of one application removal. Null for an unknown removal ID.
    #[graphql(guard = "Authenticated")]
    async fn application_remove(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<removal::ApplicationRemoveRequest>> {
        removal::status(ctx, id).await
    }

    /// The status of one clean-up of a machine. Null for an unknown clean-up ID.
    #[graphql(guard = "Authenticated")]
    async fn docker_prune(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<prune::DockerPruneRequest>> {
        prune::status(ctx, id).await
    }

    /// Devices with a recent advertisement from a paired Compose service.
    #[graphql(guard = "Authenticated")]
    async fn application_apply_targets(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<apply::ApplicationApplyTarget>> {
        apply::targets(ctx).await
    }

    /// The last lines of the log of one container (HOST-001). Never an API key.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Query.containerLog"
    )]
    async fn container_log(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        container_id: String,
        lines: Option<i32>,
    ) -> Result<ContainerLog> {
        operator_only(ctx, "containerLog")?;
        let tail = ContainerId::parse(&container_id)
            .and_then(|container| {
                Ok(Tail {
                    container,
                    lines: LineCount::new(lines)?,
                })
            })
            .map_err(to_graphql)?;
        let (reach, device, now) = asked(ctx, &device_id)?;
        log(reach, device, &tail, now).await.map_err(to_graphql)
    }

    /// The details of one container (HOST-017): the names of its environment variables and
    /// no value. Never an API key: a command or a label can hold a secret.
    #[graphql(guard = "Authenticated")]
    async fn container_detail(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        container_id: String,
    ) -> Result<ContainerDetail> {
        operator_only(ctx, "containerDetail")?;
        let container = ContainerId::parse(&container_id).map_err(to_graphql)?;
        let (reach, device, now) = asked(ctx, &device_id)?;
        detail(reach, device, &container, now)
            .await
            .map_err(to_graphql)
    }

    /// The images and the volumes of a device, with the space a clean-up can free (HOST-020).
    #[graphql(guard = "Authenticated")]
    async fn container_storage(&self, ctx: &Context<'_>, device_id: ID) -> Result<Storage> {
        let (reach, device, now) = asked(ctx, &device_id)?;
        storage(reach, device, now).await.map_err(to_graphql)
    }

    /// The networks of Docker on a device (HOST-020).
    #[graphql(guard = "Authenticated")]
    async fn container_networks(&self, ctx: &Context<'_>, device_id: ID) -> Result<Vec<Network>> {
        let (reach, device, now) = asked(ctx, &device_id)?;
        networks(reach, device, now).await.map_err(to_graphql)
    }

    /// Whether a newer image exists for each container of a device (HOST-021).
    #[graphql(guard = "Authenticated")]
    async fn container_image_updates(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<Vec<ImageUpdate>> {
        let (reach, device, now) = asked(ctx, &device_id)?;
        image_updates(reach, device, now).await.map_err(to_graphql)
    }

    /// The check of the syntax of a Compose file (HOST-022). It reaches no device and keeps
    /// nothing; the hub writes the text to no log (LOG-007).
    #[graphql(
        guard = "Authenticated",
        complexity = "TEXT_COMPLEXITY + child_complexity"
    )]
    async fn compose_file_check(&self, file: String) -> Result<Check> {
        off_the_runtime(move || check(&file)).await
    }

    /// The Compose file of one `docker run` command (HOST-022). It runs nothing, reaches no
    /// device and keeps nothing; the hub writes the command to no log (LOG-007).
    #[graphql(
        guard = "Authenticated",
        complexity = "TEXT_COMPLEXITY + child_complexity"
    )]
    async fn compose_from_docker_run(&self, command: String) -> Result<FromDockerRun> {
        off_the_runtime(move || FromDockerRun(convert(&command))).await
    }
}
