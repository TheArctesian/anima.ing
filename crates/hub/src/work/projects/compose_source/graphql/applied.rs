//! Read the saved source and Jobs evidence from one consistent snapshot.

use std::sync::Arc;

use async_graphql::{Context, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{bad, internal, on};
use crate::{
    api_errors::schema_dependency,
    clock::Clock,
    ids::DeviceId,
    work::{
        jobs::{APPLIED_SOURCE_DISPOSABLE, repository_source},
        projects::compose_source::store,
    },
};

#[derive(SimpleObject)]
pub(super) struct AppliedSource {
    commit: String,
    settled_at: DateTime<Utc>,
}

fn exact(id: &ID, field: &'static str) -> Result<Uuid> {
    id.parse::<Uuid>()
        .ok()
        .filter(|id_value| !id_value.is_nil() && id_value.to_string() == id.as_str())
        .ok_or_else(|| bad(field, "Enter an exact UUID."))
}

pub(super) async fn read(
    ctx: &Context<'_>,
    (app, device): (ID, ID),
) -> Result<Option<AppliedSource>> {
    if !APPLIED_SOURCE_DISPOSABLE {
        return Ok(None);
    }
    let app = exact(&app, "applicationId")?;
    let device = DeviceId::from(exact(&device, "deviceId")?);
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let mut tx = on(ctx).await?.begin().await.map_err(internal)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    let Some(source) = store::exact_source(&mut tx, app, device)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let applied = repository_source::read(&mut tx, (app, device), (source.0, &source.1))
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    let now = clock.now();
    Ok(applied
        .filter(|proof| proof.settled_at <= now && now < proof.evidence_until)
        .map(|proof| AppliedSource {
            commit: proof.commit_sha,
            settled_at: proof.settled_at,
        }))
}
