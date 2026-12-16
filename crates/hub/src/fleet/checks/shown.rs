//! The status each device and each of its checks shows, read at one instant from one read of the
//! standings and of the maintenance in force (CHK-004, CHK-006); batched across devices (API-005).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{Error, from_devices, status, store};
use crate::{
    fleet::{devices, maintenance},
    ids::{CheckId, DeviceId},
    status::Status,
};

/// What [`shown`] judged for the requested devices.
pub struct Shown {
    pub devices: HashMap<DeviceId, Status>,
    /// The checks of each requested device with a standing.
    pub checks: HashMap<DeviceId, Vec<(CheckId, Status)>>,
}

/// The worst of each device's checks, with pause, groups and maintenance applied.
///
/// # Errors
/// `Database`, `Devices` or `Maintenance` when a read fails.
pub async fn statuses(
    db: &PgPool,
    devices: &[DeviceId],
    now: DateTime<Utc>,
) -> Result<HashMap<DeviceId, Status>, Error> {
    let known = devices::list(db).await.map_err(from_devices)?;
    Ok(shown(db, devices, &known, now).await?.devices)
}

/// The status of one device.
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn device_status(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Status, Error> {
    let known = devices::get(db, device).await.map_err(from_devices)?;
    let mut shown = shown(db, &[device], &[known], now).await?;
    Ok(shown.devices.remove(&device).unwrap_or(Status::Unknown))
}

/// [`statuses`] with the status of each check, for a caller that already holds the devices:
/// `known` holds at least the requested devices.
///
/// # Errors
/// `Database` or `Maintenance` when a read fails.
pub async fn shown(
    db: &PgPool,
    requested: &[DeviceId],
    known: &[devices::Device],
    now: DateTime<Utc>,
) -> Result<Shown, Error> {
    let standings = store::standings(db, requested).await?;
    let active = maintenance::active_targets(db, now)
        .await
        .map_err(Error::Maintenance)?;
    let devices = status::with_reporters(db, (requested, known), &standings, &active).await?;
    let checks = status::of_checks(&standings, known, &active);
    Ok(Shown { devices, checks })
}
