//! The K1 reads of the reports of the Anima OS updater (R-905): `Device.osUpdate`,
//! `Device.expectedOfflineUntil` and `Device.osUpdateHistory` (AOS-034, AOS-046), and the root
//! `osUpdateFleet`, the OS devices of the fleet with their releases (AOS-034).

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    Context, Object, Result,
    dataloader::{DataLoader, Loader},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    model::{DeviceOsUpdate, OsUpdateHistoryEntry},
    report, store,
};
use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    clock::Clock,
    fleet::devices::{Device, DevicesById, MetricsSource},
    ids::DeviceId,
};

/// The most entries of the history in one read.
const MOST_ENTRIES: i32 = 100;

/// The newest report of each device, for `Device.osUpdate` and `Device.expectedOfflineUntil`.
pub struct ReportsOf(PgPool);

impl Loader<DeviceId> for ReportsOf {
    type Value = DeviceOsUpdate;
    type Error = Arc<super::super::Error>;

    async fn load(
        &self,
        keys: &[DeviceId],
    ) -> Result<HashMap<DeviceId, DeviceOsUpdate>, Self::Error> {
        store::reports(&self.0, keys).await.map_err(Arc::new)
    }
}

/// The loader behind `Device.osUpdate` and `Device.expectedOfflineUntil` (API-005).
#[must_use]
pub fn reports_loader(pool: PgPool) -> DataLoader<ReportsOf> {
    DataLoader::new(ReportsOf(pool), tokio::spawn)
}

/// The newest report of `device`, when its metrics source is its daemon and that daemon's newest
/// batch had one (K8 Section 4).
///
/// # Errors
/// The database failed.
pub async fn device_report(ctx: &Context<'_>, device: &Device) -> Result<Option<DeviceOsUpdate>> {
    if device.metrics_source != MetricsSource::Daemon {
        return Ok(None);
    }
    schema_dependency::<DataLoader<ReportsOf>>(ctx)?
        .load_one(device.id)
        .await
        .map_err(internal)
}

/// The deadline of the restart notice of `device` while the device is stale (MET-018) and the
/// deadline is after the hub's clock (AOS-046, MW-005).
///
/// # Errors
/// The database failed.
pub async fn expected_offline_until(
    ctx: &Context<'_>,
    device: &Device,
) -> Result<Option<DateTime<Utc>>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    Ok(device_report(ctx, device)
        .await?
        .and_then(|report| report::expected_offline_until(&report, now)))
}

/// The newest `first` entries of the update history of `device`, newest first (AOS-034).
///
/// # Errors
/// `first` is not from 1 to 100, or the database failed.
pub async fn history(
    ctx: &Context<'_>,
    device: DeviceId,
    first: i32,
) -> Result<Vec<OsUpdateHistoryEntry>> {
    if !(1..=MOST_ENTRIES).contains(&first) {
        return Err(coded("first must be 1 to 100.", ErrorCode::Validation));
    }
    store::history(schema_dependency::<PgPool>(ctx)?, device, i64::from(first))
        .await
        .map_err(internal)
}

/// The OS devices of the fleet: each device whose daemon's newest batch had a report.
pub struct OsUpdateFleet {
    devices: Vec<Device>,
    releases: usize,
    oldest_release: Option<String>,
}

#[Object]
impl OsUpdateFleet {
    /// The devices in name order; each one's `osUpdate` holds its report.
    async fn devices(&self) -> &[Device] {
        &self.devices
    }

    /// The count of the installed releases of the fleet.
    async fn releases(&self) -> i32 {
        i32::try_from(self.releases).unwrap_or(i32::MAX)
    }

    /// The oldest installed release when the fleet runs more than one; null otherwise.
    async fn oldest_release(&self) -> Option<&str> {
        self.oldest_release.as_deref()
    }
}

/// The fleet of OS devices for `Query.osUpdateFleet`.
///
/// # Errors
/// The database failed.
pub async fn fleet(ctx: &Context<'_>) -> Result<OsUpdateFleet> {
    let reported = store::fleet(schema_dependency::<PgPool>(ctx)?)
        .await
        .map_err(internal)?;
    let ids: Vec<DeviceId> = reported.iter().map(|(device, _)| *device).collect();
    let found = schema_dependency::<DataLoader<DevicesById>>(ctx)?
        .load_many(ids)
        .await
        .map_err(internal)?;
    let mut devices: Vec<Device> = found
        .into_values()
        .filter(|device| device.metrics_source == MetricsSource::Daemon)
        .collect();
    devices.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    let kept = reported
        .iter()
        .filter(|(id, _)| devices.iter().any(|device| device.id == *id))
        .map(|(_, report)| report);
    let (releases, oldest_release) = report::releases(kept);
    Ok(OsUpdateFleet {
        devices,
        releases,
        oldest_release,
    })
}
