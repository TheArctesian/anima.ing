//! Thread summaries from enrolled devices (TH21).

pub mod graphql;
pub(crate) mod handoffs;
pub mod managed;
mod model;
pub mod provisioning;
pub(in crate::fleet) mod remote;
pub(crate) use remote::MutationPace;
mod question;
pub mod sessions;
mod store;
mod upload;

pub(in crate::fleet) use upload::append;

use daemon_core::wire::{ThreadSummaries, ThreadSummariesReceipt};
use sqlx::PgConnection;

use crate::ids::DeviceId;

// Leave five seconds for clock skew inside the installed brokers' delivery cap.
const WORKSPACE_DELIVERY_WINDOW: std::time::Duration = std::time::Duration::from_secs(10);

/// The caller holds the device row lock.
pub(in crate::fleet) async fn record_announced(
    tx: &mut PgConnection,
    device: DeviceId,
    batch: Option<&ThreadSummaries>,
) -> Result<Option<ThreadSummariesReceipt>, sqlx::Error> {
    let Some(batch) = batch else {
        return Ok(None);
    };
    let count_revision = store::record_count(tx, device, batch).await?;
    let mut summaries = Vec::with_capacity(batch.summaries.len());
    for row in &batch.summaries {
        summaries.push(store::record_summary(tx, device, row).await?);
    }
    Ok(Some(ThreadSummariesReceipt {
        count_revision,
        summaries,
    }))
}

/// Expires pending remote work and resolves publication deadlines.
///
/// # Errors
/// Returns a store error if the sweep cannot complete.
pub async fn sweep_remote(db: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    remote::sweep(db).await.map_err(|error| match error {
        remote::Error::Database(error) => error,
        _ => sqlx::Error::Protocol("remote thread sweep failed".to_owned()),
    })
}
