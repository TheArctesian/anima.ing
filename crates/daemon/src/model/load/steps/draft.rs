//! The draft head (multi-token prediction) that some models keep in their own file (C3-MTP).

use std::path::Path;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::files::gguf::drafts;

use super::{At, By, Loads, OnNode};
use crate::model::load::files::prefix;

/// Only Metal is qualified (C3-MTP), and only for text: a copy with a projector loads with no draft. llama-server
/// ends the load of a model that has no head when it is told to draft, so a header that does not read is a no.
pub(super) fn with_head(model: &Path, projector: Option<&Path>) -> bool {
    cfg!(target_os = "macos")
        && projector.is_none()
        && prefix(model)
            .and_then(|header| drafts(&header))
            .is_some_and(|count| count > 0)
}

impl Loads {
    /// Loads `on_node` on its server, which the caller made room for. A load that crashes with its draft head is
    /// tried once more with no draft: a header can name a head whose weights the file does not have.
    pub(in crate::model::load) async fn load_one(
        &mut self,
        at: &At<'_>,
        on_node: OnNode,
        by: &By<'_>,
    ) -> Result<(), Cause> {
        let plain = on_node.draft_head.then(|| OnNode {
            draft_head: false,
            ..on_node.clone()
        });
        let loaded = self.load_as(at, on_node, by).await;
        match plain {
            Some(plain) if loaded == Err(Cause::LoadCrash) => {
                tracing::warn!(copy = %plain.held.copy, "The load with the draft head crashed; loading with no draft");
                self.load_as(at, plain, by).await
            }
            _ => loaded,
        }
    }
}
