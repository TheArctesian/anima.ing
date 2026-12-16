//! WS-04. Persist device-observed labels alongside identifiers. The daemon alone resolves local folders.
use crate::{
    api_errors::{FieldError, begin, commit, internal, invalid},
    fleet::events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    ids::DeviceId,
};
use async_graphql::{Context, ID, Result};
use daemon_core::wire::FolderPolicy;
use sqlx::PgPool;

#[derive(Default, sqlx::FromRow)]
pub(crate) struct Preferences {
    pub(crate) selected: Vec<String>,
    pub(crate) paused: bool,
    pub(crate) paths: Vec<String>,
}
pub(crate) async fn read(db: &PgPool, id: DeviceId) -> sqlx::Result<Preferences> {
    Ok(sqlx::query_as(
        "SELECT selected,paused,paths FROM devices.storage_folders WHERE device_id=$1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?
    .unwrap_or_default())
}
impl Preferences {
    /// Backfill a pre-migration or previously offline selection after the next report.
    pub(crate) async fn restore(
        &mut self,
        db: &PgPool,
        lookup: impl Fn(&str) -> Option<String>,
        id: DeviceId,
    ) -> sqlx::Result<()> {
        let mut changed = false;
        self.paths.resize(self.selected.len(), String::new());
        for (key, path) in self.selected.iter().zip(&mut self.paths) {
            if path.is_empty()
                && let Some(label) = lookup(key)
            {
                *path = label;
                changed = true;
            }
        }
        if changed {
            sqlx::query(
                "UPDATE devices.storage_folders SET paths=$1 WHERE device_id=$2 AND selected=$3",
            )
            .bind(&self.paths)
            .bind(id)
            .bind(&self.selected)
            .execute(db)
            .await?;
        }
        Ok(())
    }

    pub(crate) fn policy(self) -> FolderPolicy {
        if self.paused {
            return FolderPolicy {
                selected: Some(vec![]),
                recovery: vec![],
            };
        }
        let recovery = self
            .paths
            .iter()
            .filter(|p| !p.is_empty())
            .map(|path| {
                path.match_indices('/')
                    .skip(1)
                    .map(|(i, _)| daemon_core::wire::folder_id(&path[..i]))
                    .chain(std::iter::once(daemon_core::wire::folder_id(path)))
                    .collect::<Vec<_>>()
            })
            .filter(|v| v.len() <= 64)
            .collect();
        FolderPolicy {
            selected: (!self.selected.is_empty()).then_some(self.selected),
            recovery,
        }
    }
}

async fn save(
    tx: &mut sqlx::PgConnection,
    id: DeviceId,
    ids: &[String],
    lookup: impl Fn(DeviceId, &str) -> Option<String>,
) -> sqlx::Result<()> {
    if ids.is_empty() {
        sqlx::query(
            "INSERT INTO devices.storage_folders(device_id,selected,paused) VALUES ($1,'{}',true)
 ON CONFLICT(device_id) DO UPDATE SET paused=true",
        )
        .bind(id)
        .execute(tx)
        .await?;
        return Ok(());
    }
    let previous: Vec<String> =
        sqlx::query_scalar("SELECT paths FROM devices.storage_folders WHERE device_id=$1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or_default();
    let paths: Vec<_> = ids
        .iter()
        .map(|key| {
            previous
                .iter()
                .find(|p| !p.is_empty() && daemon_core::wire::folder_id(p) == *key)
                .cloned()
                .or_else(|| lookup(id, key))
                .unwrap_or_default()
        })
        .collect();
    sqlx::query(
        "INSERT INTO devices.storage_folders(device_id,selected,paths) VALUES ($1,$2,$3)
 ON CONFLICT(device_id) DO UPDATE SET selected=EXCLUDED.selected,paths=EXCLUDED.paths,paused=false",
    )
    .bind(id)
    .bind(ids)
    .bind(paths)
    .execute(tx)
    .await?;
    Ok(())
}

pub(super) async fn edit(
    ctx: &Context<'_>,
    device: ID,
    selected: Option<Vec<String>>,
    lookup: impl Fn(DeviceId, &str) -> Option<String>,
) -> Result<bool> {
    let id = super::graphql::device_id(&device).map_err(|e| invalid(&[e]))?;
    let policy = FolderPolicy {
        selected,
        recovery: vec![],
    };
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
        save(&mut tx, id, ids, lookup).await.map_err(internal)?;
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
