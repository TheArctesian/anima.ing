//! A placement is evidence, never a source of routing addresses or credentials.
use super::{Path, Server, Uuid};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    device: Uuid,
    written: DateTime<Utc>,
    copies: std::collections::BTreeMap<Uuid, Dispatch>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in crate::model_address) struct Dispatch {
    #[serde(skip_serializing)]
    server: Uuid,
    load: Uuid,
    engine: String,
    backend: String,
    release: String,
    context: Option<u32>,
    local_layers: u16,
    pub(in crate::model_address) peer_layers: u16,
    peer: Option<Uuid>,
}

pub(super) fn read(
    folder: &Path,
    device: Uuid,
    written: DateTime<Utc>,
    (copy, server): (Uuid, &Server),
) -> Option<Dispatch> {
    let bytes = super::private_bytes(folder, "placements.json").ok()?;
    let mut snapshot: Snapshot = serde_json::from_slice(&bytes).ok()?;
    if snapshot.version != 1 || snapshot.device != device || snapshot.written != written {
        return None;
    }
    let p = snapshot.copies.remove(&copy)?;
    (p.server == server.id
        && p.engine == server.engine()
        && p.release.len() <= 16
        && p.release
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'b' | b'.'))
        && matches!(
            p.backend.as_str(),
            "cuda" | "rocm" | "vulkan" | "metal" | "cpu"
        ))
    .then_some(p)
}
