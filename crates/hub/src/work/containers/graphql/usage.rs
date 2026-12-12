//! Join K8 measurements only to the exact rows returned by the authorized Docker list.

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use async_graphql::{Object, Result};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{api_errors::internal, fleet::metrics::current_container_usage, ids::DeviceId};

use super::super::model::{Container, ContainerUse};

pub(super) async fn mark(
    db: &PgPool,
    device: DeviceId,
    containers: &mut [Container],
    now: DateTime<Utc>,
) -> Result<()> {
    let Some(batch) = current_container_usage(db, device, now)
        .await
        .map_err(internal)?
    else {
        return Ok(());
    };
    let at = batch.at;
    let mut by_id: HashMap<_, _> = batch
        .items
        .into_iter()
        .map(|usage| {
            (
                usage.id,
                ContainerUse {
                    at,
                    cpu_percent: usage.cpu_percent,
                    memory_bytes: usage.memory_bytes,
                    memory_limit_bytes: usage.memory_limit_bytes,
                },
            )
        })
        .collect();
    for row in containers {
        row.usage = by_id.remove(&row.id);
    }
    Ok(())
}

#[Object]
impl ContainerUse {
    async fn cpu_percent(&self) -> Option<f64> {
        self.cpu_percent.map(f64::from)
    }

    async fn memory_bytes(&self) -> f64 {
        bytes(self.memory_bytes)
    }

    async fn memory_limit_bytes(&self) -> Option<f64> {
        self.memory_limit_bytes.map(bytes)
    }

    async fn at(&self) -> DateTime<Utc> {
        self.at
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "K8 validates these byte counts to at most 2^53 minus 1"
)]
fn bytes(value: u64) -> f64 {
    value as f64
}
