//! Per-person placement policy. A machine may always refuse work.
use async_graphql::{Context, ID, Result, SimpleObject};
use serde_json::json;
use uuid::Uuid;

use super::{
    asker,
    change::{changed, device, eligible_device},
};
use crate::{
    api_errors::{begin, commit, internal, pool},
    fleet::events::{AuditTarget, Trail},
};

#[derive(SimpleObject)]
pub struct MacTestBuilders {
    enabled: bool,
    excluded: Vec<ID>,
}

pub(super) async fn read(ctx: &Context<'_>) -> Result<MacTestBuilders> {
    let owner = asker(ctx)?.0.id;
    let (enabled, excluded) = sqlx::query_as::<_, (bool, Vec<Uuid>)>(
        "SELECT enabled, excluded FROM jobs.test_builders WHERE operator_id=$1",
    )
    .bind(owner)
    .fetch_optional(pool(ctx)?)
    .await
    .map_err(internal)?
    .unwrap_or_default();
    Ok(MacTestBuilders {
        enabled,
        excluded: excluded.into_iter().map(|id| ID(id.to_string())).collect(),
    })
}

pub(super) async fn set(ctx: &Context<'_>, enabled: bool, device_id: Option<ID>) -> Result<bool> {
    let owner = asker(ctx)?.0.id;
    let audit = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let id = device_id.as_ref().map(device).transpose()?;
    if let Some(mac) = id {
        eligible_device(&mut tx, mac).await?;
    }
    sqlx::query("INSERT INTO jobs.test_builders (operator_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(owner)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    sqlx::query(
        "UPDATE jobs.test_builders SET
        enabled=CASE WHEN $3::uuid IS NULL THEN $2 ELSE enabled END,
        excluded=CASE WHEN $3::uuid IS NULL THEN excluded
                      WHEN $2 THEN array_remove(excluded,$3)
                      WHEN $3=ANY(excluded) THEN excluded
                      ELSE array_append(excluded,$3) END WHERE operator_id=$1",
    )
    .bind(owner)
    .bind(enabled)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(internal)?;
    audit
        .write(
            &mut tx,
            changed(
                AuditTarget::Operator(owner),
                json!({"macTestBuilders":enabled,"device":device_id.map(|d|d.0)}),
            ),
        )
        .await
        .map_err(internal)?;
    commit(tx).await?;
    Ok(true)
}
