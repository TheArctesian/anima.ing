//! Short-lived mutual model-worker rendezvous. No prompts or private keys.
use serde::{Deserialize, Serialize};
use std::net::SocketAddrV4;
use uuid::Uuid;

pub const ROUTE: &str = "work/v1/model-pool";
pub const TTL: u64 = 30;
pub const RELEASE: &str = "b13146";

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// Nil lets the hub choose a compute-authorized partner in the same site.
    pub peer: Uuid,
    pub worker: bool,
    pub release: String,
    pub certificate: Vec<u8>,
    #[serde(default)]
    pub endpoint: Option<SocketAddrV4>,
    #[serde(default)]
    pub capacity: u64,
    #[serde(default)]
    pub placement: Option<Placement>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub copy: Uuid,
    pub peer: Uuid,
    pub peer_layers: u32,
    pub local_layers: u32,
    pub remote_bytes: u64,
    pub measured_tps: Option<f64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Lease {
    pub certificate: Vec<u8>,
    pub share: u8,
    #[serde(default)]
    pub peer: Uuid,
    #[serde(default)]
    pub endpoint: Option<SocketAddrV4>,
}
