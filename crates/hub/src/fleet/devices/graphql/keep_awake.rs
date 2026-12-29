//! `Device.keepAwake` and `setDeviceKeepAwake` (K1).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    Context, Enum, ID, Object, Result, SimpleObject,
    dataloader::{DataLoader, Loader},
};
use daemon_core::wire;
use serde_json::json;
use sqlx::PgPool;

use super::error::to_graphql;
use crate::{
    api_errors::{FieldError, begin, commit, internal, invalid},
    fleet::{
        access::Authenticated,
        devices::{
            self,
            keep_awake::{KeepAwake, store},
        },
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::DeviceId,
};

/// When the daemon of a device keeps its computer awake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(remote = "wire::KeepAwakeMode")]
pub enum KeepAwakeMode {
    Never,
    /// While it has mains power; a computer with no battery always has it.
    OnMains,
    Always,
}

/// What the daemon does about the sleep of its computer, from its last batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(remote = "wire::KeepAwakeState")]
pub enum KeepAwakeState {
    /// The computer does not sleep when it is idle.
    Held,
    /// Linux: idle sleep of the system is held, but a desktop session can still make it sleep.
    HeldIdle,
    /// The mode is NEVER, or the daemon does not know the mode yet.
    Off,
    /// The mode is `ON_MAINS` and the computer runs on its battery.
    OnBattery,
    /// The mode is `ON_MAINS` and the daemon cannot read where the power comes from.
    PowerUnknown,
    /// The system refused the hold, or its program is missing.
    Unavailable,
    /// The daemon cannot keep this kind of system awake.
    Unsupported,
}

/// The setting "Keep awake" of a device.
#[derive(Clone, Copy, Debug, SimpleObject)]
pub struct DeviceKeepAwake {
    /// Null: no person chose a mode, so the default applies.
    chosen: Option<KeepAwakeMode>,
    /// The mode that the hub tells the daemon. The default is `ON_MAINS` for a device that hosts
    /// applications, else NEVER.
    effective: KeepAwakeMode,
    /// Null when the device has no daemon that takes the setting.
    state: Option<KeepAwakeState>,
}

impl DeviceKeepAwake {
    fn new(setting: KeepAwake) -> Self {
        Self {
            chosen: setting.chosen.map(Into::into),
            effective: setting.effective().into(),
            state: setting.state.map(Into::into),
        }
    }

    pub(super) async fn of(ctx: &Context<'_>, device: &devices::Device) -> Result<Self> {
        let mut setting = crate::api_errors::schema_dependency::<DataLoader<KeepAwakeOf>>(ctx)?
            .load_one(device.id)
            .await
            .map_err(internal)?
            .unwrap_or_default();
        if device.metrics_source != devices::MetricsSource::Daemon {
            setting.state = None;
        }
        Ok(Self::new(setting))
    }
}

#[derive(Default)]
pub struct KeepAwakeMutation;

#[Object]
impl KeepAwakeMutation {
    /// Sets when the device's daemon keeps the computer awake; a null mode is the default. The
    /// daemon follows it after its next batch.
    #[graphql(guard = "Authenticated")]
    async fn set_device_keep_awake(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        mode: Option<KeepAwakeMode>,
    ) -> Result<DeviceKeepAwake> {
        let id: DeviceId = device_id
            .parse()
            .map_err(|_| invalid(&[FieldError::new("deviceId", "That device id is not valid.")]))?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let device = devices::store::fetch(&mut *tx, id)
            .await
            .map_err(to_graphql)?;
        let setting = store::choose(&mut tx, id, mode.map(Into::into))
            .await
            .map_err(internal)?;
        trail
            .write(&mut tx, changed(&device, setting))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(DeviceKeepAwake::new(setting))
    }
}

fn changed(device: &devices::Device, setting: KeepAwake) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} keep awake setting changed.", device.name),
        action: AuditAction::Update,
        target: AuditTarget::Device(device.id),
        change: json!({ "keepAwake": setting.chosen }),
    }
}

/// The setting of each device that has a row: one query per batch.
pub struct KeepAwakeOf(PgPool);

impl Loader<DeviceId> for KeepAwakeOf {
    type Value = KeepAwake;
    type Error = Arc<sqlx::Error>;

    async fn load(&self, keys: &[DeviceId]) -> Result<HashMap<DeviceId, KeepAwake>, Self::Error> {
        let rows = store::of(&self.0, keys).await.map_err(Arc::new)?;
        Ok(rows.into_iter().collect())
    }
}

/// The loader behind `Device.keepAwake`; no cache.
#[must_use]
pub fn keep_awake_loader(pool: PgPool) -> DataLoader<KeepAwakeOf> {
    DataLoader::new(KeepAwakeOf(pool), tokio::spawn)
}
