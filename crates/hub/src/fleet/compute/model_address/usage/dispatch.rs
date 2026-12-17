//! Only bounded machine fields are eligible. Never store raw JSON supplied by the client.
use crate::fleet::compute::copies::runtimes;
use async_graphql::{ID, InputObject};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(InputObject)]
pub(super) struct ModelDispatchInput {
    load: ID,
    engine: String,
    release: String,
    backend: String,
    context: Option<i32>,
    local_layers: i32,
    peer_layers: i32,
    peer: Option<ID>,
}

impl ModelDispatchInput {
    pub(super) fn valid(&self) -> bool {
        let valid_id = |id: &ID| id.parse::<Uuid>().is_ok_and(|u| !u.is_nil());
        let runtime = match self.engine.as_str() {
            "llama.cpp" => self.release.strip_prefix('b').is_some_and(|n| {
                !n.is_empty() && n.len() <= 9 && n.bytes().all(|b| b.is_ascii_digit())
            }),
            engine => {
                runtimes::worker(engine, &self.release).is_some()
                    && self.backend == "cuda"
                    && self.local()
            }
        };
        runtime
            && valid_id(&self.load)
            && matches!(
                self.backend.as_str(),
                "cpu" | "cuda" | "metal" | "vulkan" | "rocm"
            )
            && self.context.is_none_or(|n| (1..=16_777_216).contains(&n))
            && (0..=65535).contains(&self.local_layers)
            && (0..=65535).contains(&self.peer_layers)
            && (self.local() || (self.peer_layers > 0 && self.peer.as_ref().is_some_and(valid_id)))
    }
    pub(super) fn local(&self) -> bool {
        self.peer.is_none() && self.peer_layers == 0
    }
    pub(super) fn value(&self, native: bool, elapsed: Option<i64>) -> Value {
        json!({"version":1,"load":self.load.as_str(),"engine":self.engine,
            "release":self.release,"backend":self.backend,"context":self.context,
            "localLayers":self.local_layers,"peerLayers":self.peer_layers,
            "peer":self.peer.as_deref(),"source":if native{"runtime"}else{"stream"},
            "decodeMs":elapsed})
    }
}
