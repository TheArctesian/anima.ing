//! WS-04. Persist only opaque identifiers. The daemon alone resolves local folders.
use crate::{
    api_errors::{FieldError, begin, commit, internal, invalid},
    fleet::events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    ids::DeviceId,
};
use async_graphql::{Context, ID, Result};
use daemon_core::wire::FolderPolicy;
use sqlx::PgPool;

pub(crate) async fn read(db: &PgPool, id: DeviceId) -> sqlx::Result<FolderPolicy> {
    let selected =
        sqlx::query_scalar("SELECT selected FROM devices.storage_folders WHERE device_id=$1")
            .bind(id)
            .fetch_optional(db)
            .await?;
    Ok(FolderPolicy { selected })
}

pub(super) async fn edit(
    ctx: &Context<'_>,
    device: ID,
    selected: Option<Vec<String>>,
) -> Result<bool> {
    let id = super::graphql::device_id(&device).map_err(|e| invalid(&[e]))?;
    let policy = FolderPolicy { selected };
    if !policy.valid() {
        return Err(invalid(&[FieldError::new(
            "folderIds",
            "Choose up to ten distinct folder IDs.",
        )]));
    }
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let name: String =
        sqlx::query_scalar("SELECT name FROM devices.devices WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(&[FieldError::new("deviceId", "Device no longer exists.")]))?;
    if let Some(ids) = &policy.selected {
        sqlx::query(
            "INSERT INTO devices.storage_folders(device_id,selected) VALUES ($1,$2)
            ON CONFLICT(device_id) DO UPDATE SET selected=EXCLUDED.selected",
        )
        .bind(id)
        .bind(ids)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    } else {
        sqlx::query("DELETE FROM devices.storage_folders WHERE device_id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
    }
    trail.write(&mut tx, TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((id, name)),
        message: "Storage folder selection updated.".to_owned(),
        action: AuditAction::Update,
        target: AuditTarget::Device(id),
        change: serde_json::json!({"selectedFolderCount":policy.selected.as_ref().map(Vec::len)}),
    }).await.map_err(internal)?;
    commit(tx).await?;
    Ok(true)
}
