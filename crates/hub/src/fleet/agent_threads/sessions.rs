//! References to the agent sessions of each node, and the read of one session's content from
//! the node that has it, which the hub passes through and keeps nowhere (TH200; THR-286 to
//! THR-288; K8 Section 13).

pub mod graphql;
mod model;
mod reads;
mod store;
#[cfg(test)]
mod tests;

pub(in crate::fleet) use reads::Delivery;
pub use reads::Reads;

use daemon_core::wire::{SessionReferences, SessionReferencesReceipt};
use sqlx::PgConnection;

use crate::ids::DeviceId;

/// Keeps the node's list of references when the push brought one. The caller holds the device
/// row lock, in the push transaction (K8 Section 13.1).
pub(in crate::fleet) async fn record_listed(
    tx: &mut PgConnection,
    device: DeviceId,
    list: Option<&SessionReferences>,
) -> Result<Option<SessionReferencesReceipt>, sqlx::Error> {
    match list {
        Some(list) => store::record(tx, device, list).await.map(Some),
        None => Ok(None),
    }
}
