//! Short-lived mutual model-worker rendezvous. No addresses, prompts or keys.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const ROUTE: &str = "work/v1/model-pool";
pub const TTL: u64 = 30;
pub const RELEASE: &str = "b13146";

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    pub peer: Uuid,
    pub worker: bool,
    pub release: String,
    pub certificate: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Lease {
    pub certificate: Vec<u8>,
    pub share: u8,
}
