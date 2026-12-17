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
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::ids::DeviceId;

/// The session that an imported reference names, for a start that continues it (THR-288,
/// OD-THR149 A).
pub(in crate::fleet) struct Imported {
    pub device: DeviceId,
    pub program: String,
    pub session: String,
    pub local_model: Option<String>,
}

/// The session of the reference `id` when it is imported; `None` for an unknown reference or
/// one that is not imported.
///
/// # Errors
/// The database error.
pub(in crate::fleet) async fn imported(
    db: &PgPool,
    id: Uuid,
) -> Result<Option<Imported>, sqlx::Error> {
    Ok(store::reference(db, id)
        .await?
        .filter(|row| row.imported_at.is_some())
        .map(|row| Imported {
            device: row.device_id,
            program: row.program,
            session: row.session_id,
            local_model: row.local_model,
        }))
}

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
