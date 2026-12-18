//! Optional location work is isolated by a savepoint inside the locked enrollment.
use super::{DeviceId, HeaderMap, Push, device_key};
use crate::fleet::devices::map;
use chrono::{DateTime, Utc};
use daemon_core::wire::{LocationReport, NetworkObservation};
use sqlx::{Acquire as _, PgConnection};

pub(super) struct Position<'a> {
    pub capable: bool,
    pub report: Option<&'a LocationReport>,
    pub network: Option<&'a NetworkObservation>,
}

pub(super) fn capable(headers: &HeaderMap) -> bool {
    headers.get("x-anima-estimate").is_some_and(|v| v == "1")
}

pub(super) async fn save(
    db: &mut PgConnection,
    push: &Push<'_>,
    now: DateTime<Utc>,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    if record(&mut tx, push, now).await.is_err() {
        tracing::warn!("Device map update failed. Retaining monitoring samples.");
        tx.rollback().await?;
        Ok(false)
    } else {
        tx.commit().await?;
        Ok(true)
    }
}

async fn record(db: &mut PgConnection, push: &Push<'_>, now: DateTime<Utc>) -> sqlx::Result<()> {
    let id = push.device;
    let position = &push.position;
    sqlx::query(
        "INSERT INTO devices.map_reporting(device_id,capable,seen_at,capable_since)
         VALUES ($1,$2,$3,CASE WHEN $2 THEN $3 END)
         ON CONFLICT (device_id) DO UPDATE SET capable=$2,seen_at=$3,
         capable_since=CASE WHEN $2 THEN COALESCE(map_reporting.capable_since,$3) END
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
        map::record(db, id, report, confirmed).await?;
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

impl<'a> Position<'a> {
    pub fn new(
        headers: &HeaderMap,
        report: Option<&'a LocationReport>,
        network: Option<&'a NetworkObservation>,
    ) -> Self {
        Self {
            capable: capable(headers),
            report,
            network,
        }
    }
}

pub(super) async fn policy(
    state: &super::DaemonState,
    (device, signed): (DeviceId, super::Signed),
    headers: &HeaderMap,
    now: DateTime<Utc>,
) -> super::PushAccepted {
    let mut reply = super::PushAccepted::default();
    if capable(headers) {
        reply.request_estimate = Some(false);
        if let Some(policy) = map::policy(&state.db, device, now).await {
            reply.location_enabled = Some(policy.enabled);
            reply.request_estimate = Some(policy.enabled && policy.estimate);
            if signed == super::Signed::Confirmed
                && policy.enabled
                && headers
                    .get("x-anima-location-network")
                    .is_some_and(|v| v == "1")
            {
                reply.location_scope = policy
                    .scope
                    .try_into()
                    .ok()
                    .map(daemon_core::wire::NetworkScope);
                reply.location_sharing = policy.sharing.then_some(true);
            }
        }
    }
    reply
}
