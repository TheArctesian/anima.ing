//! The rollout GraphQL part (K1; R-900 item 3): the Updates group, `Device.update`, the planned
//! steps of a press (OD-W72) and the seven mutations of a rollout. A mutation refuses an API key
//! and a builder token (`person_only`, OD-ROL-9) and writes its change and one audit entry in one
//! transaction (ROL-022, LOG-005).

mod loaders;
mod machines;
mod plan;
mod read;
mod rollouts;
mod setting;
mod types;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub use loaders::{DeviceUpdates, device_update_loader};
use plan::RolloutPlanView;
pub use types::{
    DeviceUpdate, RolloutView, UpdateAutomatically, UpdateSetting, UpdateWindowInput, Updates,
};

use super::{Error, store};
use crate::{
    api_errors::{internal, pool, schema_dependency},
    clock::Clock,
    fleet::{access::Authenticated, metrics},
    ids::DeviceId,
};

pub(super) fn failed(error: impl Into<Error>) -> async_graphql::Error {
    internal(error.into())
}

/// The update of `device` at `now` (K8 Section 8.4), for `Device.update` of a device whose metrics
/// source is the daemon.
///
/// # Errors
///
/// The database failed.
pub async fn device_update(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<DeviceUpdate> {
    let fleet = read::Fleet::read(db).await.map_err(failed)?;
    let recorded = store::machine(db, device).await.map_err(failed)?;
    let ended = metrics::ended_daemon_tokens(db, &[device], now)
        .await
        .map_err(internal)?;
    Ok(read::device_update(
        device,
        (recorded.as_ref(), ended.contains(&device)),
        &fleet,
        now,
    ))
}

#[derive(Default)]
pub struct Query;

#[Object(name = "RolloutQuery")]
impl Query {
    /// The Updates group of the daemons of this hub (ROL-006, ROL-046, ROL-051). Open to a read key.
    #[graphql(guard = "Authenticated")]
    async fn updates(&self, ctx: &Context<'_>) -> Result<Updates> {
        let keeps = schema_dependency::<std::sync::Arc<crate::config::Config>>(ctx)
            .is_ok_and(|config| config.release_store.is_some());
        read::updates(pool(ctx)?, keeps).await.map_err(failed)
    }

    /// The steps that `startRollout` would keep now for `version` and `firstDeviceId` (OD-W72;
    /// ROL-023, ROL-025, R-908 item 2). It writes nothing. Open to a read key.
    #[graphql(guard = "Authenticated")]
    async fn rollout_plan(
        &self,
        ctx: &Context<'_>,
        version: String,
        first_device_id: Option<ID>,
    ) -> Result<RolloutPlanView> {
        let press = plan::pressed(&version, first_device_id.as_ref())?;
        let now = schema_dependency::<std::sync::Arc<dyn Clock>>(ctx)?.now();
        plan::plan(pool(ctx)?, press, now).await
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "RolloutMutation")]
impl Mutation {
    #[graphql(guard = "Authenticated")]
    async fn start_rollout(
        &self,
        ctx: &Context<'_>,
        version: String,
        first_device_id: Option<ID>,
    ) -> Result<RolloutView> {
        rollouts::start(ctx, &version, first_device_id.as_ref()).await
    }

    #[graphql(guard = "Authenticated")]
    async fn pause_rollout(&self, ctx: &Context<'_>, id: ID, paused: bool) -> Result<RolloutView> {
        rollouts::change(ctx, &id, rollouts::Change::Pause(paused)).await
    }

    #[graphql(guard = "Authenticated")]
    async fn stop_rollout(&self, ctx: &Context<'_>, id: ID) -> Result<RolloutView> {
        rollouts::change(ctx, &id, rollouts::Change::Stop).await
    }

    #[graphql(guard = "Authenticated")]
    async fn roll_back_rollout(&self, ctx: &Context<'_>, id: ID) -> Result<RolloutView> {
        rollouts::change(ctx, &id, rollouts::Change::RollBack).await
    }

    #[graphql(guard = "Authenticated")]
    async fn hold_device_update(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        held: bool,
    ) -> Result<DeviceUpdate> {
        machines::hold(ctx, &device_id, held).await
    }

    #[graphql(guard = "Authenticated")]
    async fn try_device_update_again(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<DeviceUpdate> {
        machines::try_again(ctx, &device_id).await
    }

    #[graphql(guard = "Authenticated")]
    async fn set_update_setting(
        &self,
        ctx: &Context<'_>,
        automatically: UpdateAutomatically,
        window: Option<UpdateWindowInput>,
    ) -> Result<UpdateSetting> {
        setting::set(ctx, automatically, window).await
    }
}
