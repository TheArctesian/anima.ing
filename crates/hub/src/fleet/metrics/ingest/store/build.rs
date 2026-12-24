//! The build of each device's daemon on `metrics.daemons` (K2 0729; R-897, ROL-051).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::wire::{DaemonBuild, Updater};
use sqlx::{PgConnection, PgPool};

use crate::ids::DeviceId;

/// Keeps the build of the batch taken at `at`: `None` (a daemon older than R-897) clears it, and
/// an earlier batch that commits later leaves the newer build, as the version.
pub(in crate::fleet::metrics::ingest) async fn record(
    conn: &mut PgConnection,
    device: DeviceId,
    build: Option<&DaemonBuild>,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE metrics.daemons SET build_version_known = $3, build_commit = $4, \
             build_architecture = $5, build_updater = $6 \
         WHERE device_id = $1 AND last_batch_at = $2",
    )
    .bind(device)
    .bind(at)
    .bind(build.map(|b| b.version_known))
    .bind(build.and_then(|b| b.commit.as_deref()))
    .bind(build.map(|b| b.architecture.as_str()))
    .bind(build.map(|b| b.updater.as_str()))
    .execute(conn)
    .await?;
    Ok(())
}

/// The build of each of `devices` whose newest batch had one; `None` for a stored updater this
/// version does not know.
pub(in crate::fleet::metrics) async fn builds(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<Option<HashMap<DeviceId, DaemonBuild>>, sqlx::Error> {
    let rows: Vec<(DeviceId, bool, Option<String>, String, String)> = sqlx::query_as(
        "SELECT device_id, build_version_known, build_commit, build_architecture, build_updater \
         FROM metrics.daemons WHERE device_id = ANY($1) AND build_version_known IS NOT NULL",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(device, version_known, commit, architecture, updater)| {
            let updater = Updater::parse(&updater)?;
            let build = DaemonBuild {
                version_known,
                commit,
                architecture,
                updater,
            };
            Some((device, build))
        })
        .collect())
}
