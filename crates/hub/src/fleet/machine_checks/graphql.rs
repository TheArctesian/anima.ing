//! The K1 read `Device.machineCheck` (AOS-048, R-NEW-machinecheck).

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    Context, Result,
    dataloader::{DataLoader, Loader},
};
use sqlx::PgPool;

use super::{
    Error, model,
    model::{DeviceMachineCheck, Received},
    store,
};
use crate::{
    api_errors::{internal, schema_dependency},
    clock::Clock,
    fleet::devices::{Device, MetricsSource},
    ids::DeviceId,
};

/// The newest report of each device.
pub struct ReportsOf(PgPool);

impl Loader<DeviceId> for ReportsOf {
    type Value = Received;
    type Error = Arc<Error>;

    async fn load(&self, keys: &[DeviceId]) -> Result<HashMap<DeviceId, Received>, Self::Error> {
        store::reports(&self.0, keys).await.map_err(Arc::new)
    }
}

/// The loader behind `Device.machineCheck` (API-005).
#[must_use]
pub fn reports_loader(pool: PgPool) -> DataLoader<ReportsOf> {
    DataLoader::new(ReportsOf(pool), tokio::spawn)
}

/// The newest report of `device`, when its metrics source is its daemon and that daemon's newest
/// batch had one.
///
/// # Errors
/// The database failed.
pub async fn device_report(
    ctx: &Context<'_>,
    device: &Device,
) -> Result<Option<DeviceMachineCheck>> {
    if device.metrics_source != MetricsSource::Daemon {
        return Ok(None);
    }
    let report = schema_dependency::<DataLoader<ReportsOf>>(ctx)?
        .load_one(device.id)
        .await
        .map_err(internal)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    Ok(report.and_then(|report| model::served(&report, now)))
}
