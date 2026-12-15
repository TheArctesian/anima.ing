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
    device_id: ID,
    group_name: Option<String>,
    observed_at: Option<DateTime<Utc>>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    accuracy: Option<f64>,
}

pub(crate) async fn record(
    db: &mut PgConnection,
    id: DeviceId,
    report: &LocationReport,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO devices.map_fixes (device_id, observed_at, latitude, longitude, accuracy)
        VALUES ($1,$2,$3,$4,$5) ON CONFLICT (device_id) DO UPDATE SET
        observed_at=EXCLUDED.observed_at, latitude=EXCLUDED.latitude,
        longitude=EXCLUDED.longitude, accuracy=EXCLUDED.accuracy
        WHERE map_fixes.observed_at < EXCLUDED.observed_at",
    )
    .bind(id)
    .bind(report.at)
    .bind(report.fix.map(|f| f.latitude))
    .bind(report.fix.map(|f| f.longitude))
    .bind(report.fix.map(|f| f.accuracy))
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
    device_id: DeviceId,
    name: Option<String>,
    observed_at: Option<DateTime<Utc>>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    accuracy: Option<f64>,
}

pub(super) async fn read(ctx: &Context<'_>) -> Result<Vec<DeviceMapEntry>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let rows = sqlx::query_as::<_, Row>(
        "SELECT device_id, name, observed_at, latitude, longitude, accuracy
        FROM devices.map_groups FULL JOIN
        (SELECT * FROM devices.map_fixes WHERE latitude IS NOT NULL AND observed_at > $1) f
        USING (device_id) ORDER BY device_id",
    )
    .bind(now - TimeDelta::minutes(5))
    .fetch_all(pool(ctx)?)
    .await
    .map_err(internal)?;
    Ok(rows
        .into_iter()
        .map(|row| DeviceMapEntry {
            device_id: ID(row.device_id.to_string()),
            group_name: row.name,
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
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let found = sqlx::query_as::<_, (DeviceId, String)>(
        "SELECT id,name FROM devices.devices WHERE id=ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(&ids)
    .fetch_all(&mut *tx)
    .await
    .map_err(internal)?;
    if found.len() != ids.len() {
        return Err(invalid(&[FieldError::new(
            "deviceIds",
            "A device no longer exists.",
        )]));
    }
    if let Some(group) = name {
        sqlx::query(
            "INSERT INTO devices.map_groups (device_id,name) SELECT unnest($1::uuid[]), $2
            ON CONFLICT (device_id) DO UPDATE SET name=EXCLUDED.name",
        )
        .bind(&ids)
        .bind(group)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    } else {
        sqlx::query("DELETE FROM devices.map_groups WHERE device_id=ANY($1)")
            .bind(&ids)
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
                    message: "Device map grouping updated.".to_owned(),
                    action: AuditAction::Update,
                    target: AuditTarget::Device(id),
                    change: serde_json::json!({"mapGroupOverride":name.is_some()}),
                },
            )
            .await
            .map_err(internal)?;
    }
    commit(tx).await?;
    Ok(true)
}
