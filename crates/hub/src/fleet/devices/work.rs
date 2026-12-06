//! The port behind `Device.work` (K1, USE-004, ROU-006, R-NEW-w5workread): the work domain gives
//! itself at wiring, so `devices` never imports it (REPO-004).

use std::{collections::HashMap, sync::Arc};

use async_graphql::SimpleObject;
use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::ids::DeviceId;

/// The work state of one device's daemon for this hub, at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceWork {
    pub on_at_machine: bool,
    pub on_in_hub: bool,
    pub held_off_until: Option<DateTime<Utc>>,
    pub excluded: bool,
}

/// The work domain could not read its state; the cause is kept for the log.
#[derive(Clone, Debug, thiserror::Error)]
#[error("the work state of the devices cannot be read: {0}")]
pub struct WorkUnreadable(pub Arc<dyn std::error::Error + Send + Sync>);

#[async_trait]
pub trait WorkStates: Send + Sync {
    /// The work state of each of `devices` that the hub holds one for; the others have no entry.
    ///
    /// # Errors
    /// [`WorkUnreadable`] when the state cannot be read.
    async fn work_of(
        &self,
        devices: &[DeviceId],
    ) -> Result<HashMap<DeviceId, DeviceWork>, WorkUnreadable>;
}
