//! K1 `DirectSession`, the answer of `openDirectSession` (K4 Section 15.1).

use async_graphql::Object;

use crate::fleet::sessions::tunnel::direct::{HubReason, Way};

pub(super) struct DirectSession(pub(super) Way);

#[Object]
impl DirectSession {
    /// A secret (LNK-008): for the link of the client's computer only, never for a log.
    async fn address(&self) -> Option<&str> {
        match &self.0 {
            Way::Direct(address) => Some(address),
            Way::ThroughHub(_) => None,
        }
    }

    async fn hub_reason(&self) -> Option<HubReason> {
        match &self.0 {
            Way::Direct(_) => None,
            Way::ThroughHub(reason) => Some(*reason),
        }
    }
}
