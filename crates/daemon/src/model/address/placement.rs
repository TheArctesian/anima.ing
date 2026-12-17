//! Dispatch provenance bound to the exact private inventory snapshot.
use super::{List, files::Place};
use serde_json::json;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::model) struct Layout {
    pub context: Option<u32>,
    pub layers: Option<(usize, usize, Option<Uuid>)>,
}

pub(super) fn write(path: &Place, list: &List<'_>) -> std::io::Result<()> {
    let mut copies = std::collections::BTreeMap::new();
    for server in &list.servers {
        for c in &server.copies {
            let Some(layout) = c.layout else { continue };
            let (local, remote, peer) = layout.layers.unwrap_or_default();
            copies.insert(
                c.copy,
                json!({
                    "server":server.id,
                    "load":c.generation,
                    "engine":if server.model_id.is_some() {server.runtime}else{"llama.cpp"},
                    "backend":server.backend,"release":server.release,
                    "context":layout.context,
                    "localLayers":local,"peerLayers":remote,"peer":peer
                }),
            );
        }
    }
    path.publish(
        "placements.json",
        &serde_json::to_vec(&json!({
            "version":1, "device": list.device, "written":list.written, "copies":copies
        }))?,
    )
}
