//! Optional location work is isolated by a savepoint inside the locked enrollment.
use super::{DeviceId, HeaderMap, Push, device_key};
use crate::fleet::devices::map;
use chrono::{DateTime, Utc};
use daemon_core::wire::{LocationReport, NetworkObservation};
use sqlx::{Acquire as _, PgConnection, PgPool};

pub(super) struct Position<'a> {
    pub capable: bool,
    pub report: Option<&'a LocationReport>,
    pub network: Option<&'a NetworkObservation>,
}

pub(super) fn capable(headers: &HeaderMap) -> bool {
    headers.get("x-anima-estimate").is_some_and(|v| v == "1")
}

pub(super) async fn scope(db: &PgPool, device: DeviceId, headers: &HeaderMap) -> Option<[u8; 32]> {
    if !capable(headers)
        || headers
            .get("x-anima-location-network")
            .is_none_or(|v| v != "1")
    {
        return None;
    }
    sqlx::query_scalar::<_, Vec<u8>>(
        "SELECT scope FROM devices.map_scope WHERE NOT EXISTS
         (SELECT FROM devices.map_opt_out WHERE device_id=$1)",
    )
    .bind(device)
    .fetch_optional(db)
    .await
    .ok()??
    .try_into()
    .ok()
}

pub(super) async fn save(
    db: &mut PgConnection,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    if record(&mut tx, push, now).await.is_err() {
        tracing::warn!("Device map update failed. Retaining monitoring samples.");
        tx.rollback().await
    } else {
        tx.commit().await
    }
}

async fn record(db: &mut PgConnection, push: &Push<'_>, now: DateTime<Utc>) -> sqlx::Result<()> {
    let id = push.device;
    let position = &push.position;
    sqlx::query(
        "INSERT INTO devices.map_reporting(device_id,capable,seen_at) VALUES ($1,$2,$3)
         ON CONFLICT (device_id) DO UPDATE SET capable=$2,seen_at=$3
         WHERE map_reporting.capable <> $2 OR map_reporting.seen_at IS NULL
         OR map_reporting.seen_at < $3 - interval '1 minute'",
    )
    .bind(id)
    .bind(position.capable)
    .bind(now)
    .execute(&mut *db)
    .await?;
    if position.report.is_none() && position.network.is_none() {
        return Ok(());
    }
    let confirmed = match push.threshold_verification {
        Some((signer, _)) => device_key::store::still_confirmed(db, id, signer).await?,
        None => false,
    };
    if confirmed
        && position.capable
        && let Some(network) = position.network
    {
        observe(db, id, network).await?;
    }
    if let Some(report) = position.report {
        map::record(db, id, report).await?;
        if confirmed && report.fix.is_some() {
            sqlx::query(
                "UPDATE devices.map_reporting SET signed_fix_at=$2
                WHERE device_id=$1 AND reject_through=$2 AND NOT withdrawn AND share_location",
            )
            .bind(id)
            .bind(report.at)
            .execute(db)
            .await?;
        }
    }
    Ok(())
}

async fn observe(
    db: &mut PgConnection,
    id: DeviceId,
    sample: &NetworkObservation,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO devices.map_network(device_id,observed_at,token,joined_at)
         SELECT $1,$2,$3,$2 FROM devices.map_reporting r WHERE r.device_id=$1
         AND (r.reject_through IS NULL OR r.reject_through < $2)
         AND NOT EXISTS (SELECT FROM devices.map_opt_out WHERE device_id=$1)
         ON CONFLICT(device_id) DO UPDATE SET observed_at=$2,token=$3,
         joined_at=CASE WHEN map_network.token IS DISTINCT FROM $3 OR
             map_network.observed_at < $2 - interval '2 minutes' THEN $2 ELSE map_network.joined_at END
         WHERE map_network.observed_at < $2",
    ).bind(id).bind(sample.at).bind(sample.token.as_ref().map(<[u8;32]>::as_slice)).execute(db).await?;
    Ok(())
}
