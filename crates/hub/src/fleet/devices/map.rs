//! The last observation and the operator's grouping are independent.
mod resolution;
mod settings;
#[cfg(test)]
mod tests;

use async_graphql::{Context, ID, Result, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::LocationReport;
use sqlx::{PgConnection, PgPool};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    api_errors::{FieldError, begin, commit, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    ids::DeviceId,
};

#[derive(SimpleObject)]
pub(super) struct DeviceMapEntry {
    automatic_location: bool,
    location_status: String,
    expires_at: Option<DateTime<Utc>>,
    share_location: bool,
    inherited: bool,
    confidence: String,
    device_id: ID,
    group_name: Option<String>,
    pin_name: Option<String>,
    pin_latitude: Option<f64>,
    pin_longitude: Option<f64>,
    category: Option<String>,
    source: Option<String>,
    observed_at: Option<DateTime<Utc>>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    accuracy: Option<f64>,
}

/// An authenticated check-in grants one estimate only when the previous fix needs refreshing.
#[derive(Default, sqlx::FromRow)]
pub(crate) struct Policy {
    pub enabled: bool,
    pub estimate: bool,
    pub sharing: bool,
    pub scope: Vec<u8>,
}

pub(crate) async fn policy(db: &PgPool, id: DeviceId, now: DateTime<Utc>) -> Option<Policy> {
    sqlx::query_as(
        "SELECT NOT EXISTS (SELECT FROM devices.map_opt_out WHERE device_id=$1) AS enabled,
        NOT EXISTS (SELECT FROM devices.map_fixes WHERE device_id=$1 AND latitude IS NOT NULL
        AND observed_at > CASE WHEN source IN ('system','gps','cloud') THEN $3::timestamptz ELSE $2::timestamptz END) AS estimate,
        EXISTS (SELECT FROM devices.map_reporting WHERE device_id=$1 AND share_location AND NOT withdrawn) AS sharing, scope FROM devices.map_scope",
    )
    .bind(id)
    .bind(now - TimeDelta::minutes(3))
    .bind(now - TimeDelta::minutes(5))
    .fetch_one(db)
    .await
    .ok()
}

pub(crate) async fn record(
    db: &mut PgConnection,
    id: DeviceId,
    report: &LocationReport,
    confirmed: bool,
) -> sqlx::Result<()> {
    // The push and preference paths lock the same device before reading consent.
    sqlx::query("SELECT id FROM devices.devices WHERE id=$1 FOR UPDATE")
        .bind(id)
        .execute(&mut *db)
        .await?;
    sqlx::query(
        "WITH accepted AS (
            INSERT INTO devices.map_reporting (device_id, reject_through, withdrawn)
            SELECT $1,$2,$3::float8 IS NULL
            WHERE NOT EXISTS (SELECT FROM devices.map_opt_out WHERE device_id=$1)
              AND NOT EXISTS (SELECT FROM devices.map_fixes WHERE device_id=$1 AND
                (observed_at > $2 OR (observed_at = $2 AND $3 IS NOT NULL) OR
                 (source IN ('system','gps') AND $6::text IN ('cloud','network')
                  AND observed_at > $2 - interval '5 minutes') OR
                 (source='cloud' AND $6='network' AND observed_at > $2 - interval '5 minutes')))
            ON CONFLICT (device_id) DO UPDATE SET
                reject_through=EXCLUDED.reject_through, withdrawn=EXCLUDED.withdrawn,
                signed_fix_at=CASE WHEN $7 AND map_reporting.share_location AND NOT EXCLUDED.withdrawn
                    AND map_reporting.share_since < $2 THEN $2 END
            WHERE map_reporting.reject_through IS NULL OR map_reporting.reject_through < $2
                OR (map_reporting.reject_through = $2 AND EXCLUDED.withdrawn)
            RETURNING device_id
        )
        INSERT INTO devices.map_fixes (device_id,observed_at,latitude,longitude,accuracy,source)
        SELECT device_id,$2,$3,$4,$5,$6 FROM accepted
        ON CONFLICT (device_id) DO UPDATE SET
        observed_at=EXCLUDED.observed_at, latitude=EXCLUDED.latitude,
        longitude=EXCLUDED.longitude, accuracy=EXCLUDED.accuracy, source=EXCLUDED.source",
    )
    .bind(id)
    .bind(report.at)
    .bind(report.fix.map(|f| f.latitude))
    .bind(report.fix.map(|f| f.longitude))
    .bind(report.fix.map(|f| f.accuracy))
    .bind(report.fix.map(|f| f.source.label()))
    .bind(confirmed)
    .execute(&mut *db)
    .await?;
    if report.fix.is_none() {
        // A delayed withdrawal can precede the latest fix but still invalidate a network.
        sqlx::query("WITH barrier AS (
            UPDATE devices.map_reporting SET network_reject_through=GREATEST(network_reject_through,$2),
              share_location=share_location AND COALESCE(share_since > $2,false),
              signed_fix_at=CASE WHEN share_since > $2 THEN signed_fix_at END,
              share_since=CASE WHEN share_since > $2 THEN share_since END
            WHERE device_id=$1 RETURNING device_id)
            DELETE FROM devices.map_network WHERE device_id IN (SELECT device_id FROM barrier) AND observed_at <= $2")
            .bind(id)
            .bind(report.at)
            .execute(db)
            .await?;
    }
    Ok(())
}

pub(crate) async fn expire(db: &PgPool, now: DateTime<Utc>) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM devices.map_network WHERE observed_at <= $1")
        .bind(now - TimeDelta::minutes(2))
        .execute(db)
        .await?;
    sqlx::query("DELETE FROM devices.map_fixes WHERE observed_at <= $1 AND (latitude IS NULL OR observed_at <= $2)")
        .bind(now - TimeDelta::minutes(5))
        .bind(now - TimeDelta::days(7))
        .execute(db)
        .await?;
    Ok(())
}

pub(super) async fn read(ctx: &Context<'_>) -> Result<Vec<DeviceMapEntry>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let mut db = pool(ctx)?.acquire().await.map_err(internal)?;
    resolution::entries(&mut db, now, None)
        .await
        .map_err(internal)
}

fn checked_ids(ids: &[ID], name: Option<&str>) -> Result<Vec<Uuid>> {
    if ids.is_empty() || ids.len() > 1000 {
        return Err(invalid(&[FieldError::new(
            "deviceIds",
            "Choose between 1 and 1000 devices.",
        )]));
    }
    let mut ids = ids
        .iter()
        .map(|id| {
            super::graphql::device_id(id)
                .map(Uuid::from)
                .map_err(|e| invalid(&[e]))
        })
        .collect::<Result<Vec<_>>>()?;
    ids.sort_unstable();
    ids.dedup();
    if name
        .is_some_and(|n| n.trim() != n || n.chars().count() > 48 || n.chars().any(char::is_control))
    {
        return Err(invalid(&[FieldError::new(
            "name",
            "Use up to 48 characters without surrounding spaces or control characters.",
        )]));
    }
    Ok(ids)
}

pub(super) async fn edit(ctx: &Context<'_>, ids: Vec<ID>, name: Option<String>) -> Result<bool> {
    let name = name.as_deref();
    let ids = checked_ids(&ids, name)?;
    change(ctx, &ids, Edit::Group(name)).await
}

#[derive(async_graphql::InputObject, Default)]
pub(super) struct DevicePlacementInput {
    automatic_location: Option<bool>,
    share_location: Option<bool>,
    pin_name: Option<String>,
    pin_latitude: Option<f64>,
    pin_longitude: Option<f64>,
    category: Option<String>,
}

pub(super) async fn place(
    ctx: &Context<'_>,
    id: ID,
    input: Option<DevicePlacementInput>,
) -> Result<bool> {
    let ids = checked_ids(&[id], None)?;
    let input = input.unwrap_or_default();
    let valid = match (&input.pin_name, input.pin_latitude, input.pin_longitude) {
        (None, None, None) => true,
        (Some(name), Some(lat), Some(lng)) => {
            !name.is_empty()
                && name.trim() == name
                && name.chars().count() <= 80
                && !name.chars().any(char::is_control)
                && lat.abs() <= 85.
                && lng.abs() <= 180.
        }
        _ => false,
    };
    if (input.automatic_location.is_some() && input.share_location.is_some())
        || ((input.automatic_location.is_some() || input.share_location.is_some())
            && (input.pin_name.is_some() || input.category.is_some()))
        || !valid
        || !matches!(
            input.category.as_deref(),
            None | Some("cloud" | "server" | "workstation" | "mobile")
        )
    {
        return Err(invalid(&[FieldError::new(
            "input",
            "Change automatic location and sharing separately. Supply a valid category and all or none of the pin fields.",
        )]));
    }
    change(ctx, &ids, Edit::Placement(&input)).await
}

pub(super) async fn clear(ctx: &Context<'_>, ids: Vec<ID>) -> Result<bool> {
    let ids = checked_ids(&ids, None)?;
    change(ctx, &ids, Edit::Clear).await
}

enum Edit<'a> {
    Clear,
    Placement(&'a DevicePlacementInput),
    Group(Option<&'a str>),
}

async fn change(ctx: &Context<'_>, ids: &[Uuid], edit: Edit<'_>) -> Result<bool> {
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let found = sqlx::query_as::<_, (DeviceId, String)>(
        "SELECT id,name FROM devices.devices WHERE id=ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(&mut *tx)
    .await
    .map_err(internal)?;
    if found.len() != ids.len() {
        return Err(invalid(&[FieldError::new(
            "deviceIds",
            "A device no longer exists.",
        )]));
    }
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    match edit {
        Edit::Placement(p) => settings::pin(&mut tx, ids[0], p, now).await?,
        Edit::Clear => settings::clear(&mut tx, ids, now).await?,
        Edit::Group(Some(group)) => {
            sqlx::query(
                "INSERT INTO devices.map_groups (device_id,name) SELECT unnest($1::uuid[]), $2
            ON CONFLICT (device_id) DO UPDATE SET name=EXCLUDED.name",
            )
            .bind(ids)
            .bind(group)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
        }
        Edit::Group(None) => {
            sqlx::query("DELETE FROM devices.map_groups WHERE device_id=ANY($1)")
                .bind(ids)
                .execute(&mut *tx)
                .await
                .map_err(internal)?;
        }
    }
    for (id, device) in found {
        trail
            .clone()
            .write(
                &mut tx,
                TrailEntry {
                    source: Source::Device,
                    severity: Severity::Info,
                    device: Some((id, device)),
                    message: "Device map settings updated.".to_owned(),
                    action: AuditAction::Update,
                    target: AuditTarget::Device(id),
                    change: audit_change(&edit),
                },
            )
            .await
            .map_err(internal)?;
    }
    commit(tx).await?;
    Ok(true)
}

fn audit_change(edit: &Edit<'_>) -> serde_json::Value {
    match edit {
        Edit::Clear => serde_json::json!({"mapPin":false}),
        Edit::Placement(DevicePlacementInput {
            share_location: Some(share),
            ..
        }) => serde_json::json!({"shareLocation":share}),
        Edit::Group(name) => serde_json::json!({"mapGroupOverride": name.is_some()}),
        Edit::Placement(DevicePlacementInput {
            automatic_location: Some(enabled),
            ..
        }) => serde_json::json!({"automaticLocation": enabled}),
        Edit::Placement(p) => {
            serde_json::json!({"mapPin": p.pin_name.is_some(), "category": p.category})
        }
    }
}
