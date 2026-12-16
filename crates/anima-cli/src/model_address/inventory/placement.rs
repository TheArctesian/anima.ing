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

impl Dispatch {
    fn local_cuda(&self, version: &str) -> bool {
        self.release == version
            && self.backend == "cuda"
            && self.peer_layers == 0
            && self.peer.is_none()
    }

    fn valid(&self, server: &Server) -> bool {
        if self.server != server.id || self.engine != server.engine() || self.load.is_nil() {
            return false;
        }
        match self.engine.as_str() {
            "magnitude" => self.local_cuda("0.3.29"),
            "rustingstrata" => self.local_cuda("1.8.5"),
            "llama.cpp" => {
                self.release.strip_prefix('b').is_some_and(|n| {
                    !n.is_empty() && n.len() <= 9 && n.bytes().all(|c| c.is_ascii_digit())
                }) && matches!(
                    self.backend.as_str(),
                    "cuda" | "rocm" | "vulkan" | "metal" | "cpu"
                )
            }
            _ => false,
        }
    }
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
    p.valid(server).then_some(p)
}
