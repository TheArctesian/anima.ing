//! The last observation and the operator's grouping are independent.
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
pub(crate) async fn request_estimate(
    db: &PgPool,
    id: DeviceId,
    now: DateTime<Utc>,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT FROM devices.map_opt_out WHERE device_id=$1)
        AND NOT EXISTS (SELECT FROM devices.map_fixes WHERE device_id=$1 AND latitude IS NOT NULL
        AND observed_at > CASE WHEN source IN ('system','gps') THEN $3::timestamptz ELSE $2::timestamptz END)",
    )
    .bind(id)
    .bind(now - TimeDelta::minutes(3))
    .bind(now - TimeDelta::minutes(4))
    .fetch_one(db)
    .await
}

pub(crate) async fn record(
    db: &mut PgConnection,
    id: DeviceId,
    report: &LocationReport,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO devices.map_fixes (device_id, observed_at, latitude, longitude, accuracy, source)
        SELECT $1,$2,$3,$4,$5,$6::text
        WHERE $6::text IS NULL OR $6 NOT IN ('cloud','network') OR NOT EXISTS
        (SELECT FROM devices.map_opt_out WHERE device_id=$1)
        ON CONFLICT (device_id) DO UPDATE SET
        observed_at=EXCLUDED.observed_at, latitude=EXCLUDED.latitude,
        longitude=EXCLUDED.longitude, accuracy=EXCLUDED.accuracy, source=EXCLUDED.source
        WHERE map_fixes.observed_at < EXCLUDED.observed_at
        AND NOT (COALESCE(EXCLUDED.source IN ('cloud','network'),false)
            AND COALESCE(map_fixes.source IN ('system','gps'),false)
            AND map_fixes.observed_at > EXCLUDED.observed_at - interval '4 minutes')",
    )
    .bind(id)
    .bind(report.at)
    .bind(report.fix.map(|f| f.latitude))
    .bind(report.fix.map(|f| f.longitude))
    .bind(report.fix.map(|f| f.accuracy))
    .bind(report.fix.map(|f| f.source.label()))
    .execute(db)
    .await?;
    Ok(())
}

pub(crate) async fn expire(db: &PgPool, now: DateTime<Utc>) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM devices.map_fixes WHERE observed_at <= $1")
        .bind(now - TimeDelta::minutes(5))
        .execute(db)
        .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct Row {
    automatic_location: bool,
    device_id: DeviceId,
    name: Option<String>,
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

pub(super) async fn read(ctx: &Context<'_>) -> Result<Vec<DeviceMapEntry>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let rows = sqlx::query_as::<_, Row>(
        "SELECT device_id, disabled.device_id IS NULL AS automatic_location, name, pin_name,pin_latitude,pin_longitude,category,source,observed_at, latitude, longitude, accuracy
        FROM devices.map_groups FULL JOIN devices.map_placements USING (device_id) FULL JOIN
        (SELECT * FROM devices.map_fixes WHERE latitude IS NOT NULL AND observed_at > $1) f
        USING (device_id) FULL JOIN devices.map_opt_out disabled USING (device_id) ORDER BY device_id",
    )
    .bind(now - TimeDelta::minutes(5))
    .fetch_all(pool(ctx)?)
    .await
    .map_err(internal)?;
    Ok(rows
        .into_iter()
        .map(|row| DeviceMapEntry {
            automatic_location: row.automatic_location,
            device_id: ID(row.device_id.to_string()),
            group_name: row.name,
            pin_name: row.pin_name,
            pin_latitude: row.pin_latitude,
            pin_longitude: row.pin_longitude,
            category: row.category,
            source: row.source,
            observed_at: row.observed_at,
            latitude: row.latitude,
            longitude: row.longitude,
            accuracy: row.accuracy,
        })
        .collect())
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
    change(ctx, &ids, name, None).await
}

#[derive(async_graphql::InputObject, Default)]
pub(super) struct DevicePlacementInput {
    automatic_location: Option<bool>,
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
    if (input.automatic_location.is_some()
        && (input.pin_name.is_some() || input.category.is_some()))
        || !valid
        || !matches!(
            input.category.as_deref(),
            None | Some("cloud" | "server" | "workstation" | "mobile")
        )
    {
        return Err(invalid(&[FieldError::new(
            "input",
            "Change automatic location separately. Supply a valid category and all or none of the pin fields.",
        )]));
    }
    change(ctx, &ids, None, Some(&input)).await
}

async fn pin(db: &mut PgConnection, id: Uuid, p: &DevicePlacementInput) -> Result<()> {
    if let Some(enabled) = p.automatic_location {
        let query = if enabled {
            "DELETE FROM devices.map_opt_out WHERE device_id=$1"
        } else {
            "WITH disabled AS (INSERT INTO devices.map_opt_out (device_id) VALUES ($1) ON CONFLICT DO NOTHING)
             DELETE FROM devices.map_fixes WHERE device_id=$1 AND source IN ('cloud','network')"
        };
        sqlx::query(query)
            .bind(id)
            .execute(db)
            .await
            .map_err(internal)?;
    } else if p.pin_name.is_none() && p.category.is_none() {
        sqlx::query("DELETE FROM devices.map_placements WHERE device_id=$1")
            .bind(id)
            .execute(db)
            .await
            .map_err(internal)?;
    } else {
        sqlx::query("INSERT INTO devices.map_placements (device_id,pin_name,pin_latitude,pin_longitude,category)
            VALUES ($1,$2,$3,$4,$5) ON CONFLICT (device_id) DO UPDATE SET
            pin_name=EXCLUDED.pin_name, pin_latitude=EXCLUDED.pin_latitude,
            pin_longitude=EXCLUDED.pin_longitude,category=EXCLUDED.category")
            .bind(id).bind(&p.pin_name).bind(p.pin_latitude).bind(p.pin_longitude).bind(&p.category)
            .execute(db).await.map_err(internal)?;
    }
    Ok(())
}

async fn change(
    ctx: &Context<'_>,
    ids: &[Uuid],
    name: Option<&str>,
    placement: Option<&DevicePlacementInput>,
) -> Result<bool> {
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
    if let Some(p) = placement {
        pin(&mut tx, ids[0], p).await?;
    } else if let Some(group) = name {
        sqlx::query(
            "INSERT INTO devices.map_groups (device_id,name) SELECT unnest($1::uuid[]), $2
            ON CONFLICT (device_id) DO UPDATE SET name=EXCLUDED.name",
        )
        .bind(ids)
        .bind(group)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    } else {
        sqlx::query("DELETE FROM devices.map_groups WHERE device_id=ANY($1)")
            .bind(ids)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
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
                    change: audit_change(placement, name),
                },
            )
            .await
            .map_err(internal)?;
    }
    commit(tx).await?;
    Ok(true)
}

fn audit_change(placement: Option<&DevicePlacementInput>, name: Option<&str>) -> serde_json::Value {
    match placement {
        None => serde_json::json!({"mapGroupOverride": name.is_some()}),
        Some(DevicePlacementInput {
            automatic_location: Some(enabled),
            ..
        }) => serde_json::json!({"automaticLocation": enabled}),
        Some(p) => serde_json::json!({"mapPin": p.pin_name.is_some(), "category": p.category}),
    }
}
