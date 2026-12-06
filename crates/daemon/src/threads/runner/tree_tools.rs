//! Authorize the thread tool only for freshly started, non-managed Codex roots.

use std::path::Path;

use agent_threads::control::{RunState, ThreadRow};
use agent_threads::drive::Program;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;
use uuid::Uuid;

use super::{
    Runner,
    codex::{Codex, TREE_MCP_VERSION},
    start::NewThread,
    thread_mcp,
};

impl Runner {
    pub(super) fn open_tree_mcp(&self, person_socket: bool) -> Option<thread_mcp::Broker> {
        if !person_socket || !super::serves_a_person(self.dir.parent().unwrap_or(&self.dir)) {
            return None;
        }
        thread_mcp::Broker::bind(&self.dir)
            .map_err(|_| {
                tracing::warn!("the local thread tool broker could not start");
            })
            .ok()
    }

    pub(super) fn codex_for_start(
        &mut self,
        row: &ThreadRow,
        new: &NewThread,
        path: &Path,
    ) -> Option<Codex> {
        let daemon = self.dir.parent().unwrap_or(&self.dir);
        let mut codex = Codex::for_row(row, new.effort, daemon)?;
        if new.managed_id.is_none()
            && self
                .silence
                .version(path)
                .and_then(|version| version.strip_prefix("codex-cli "))
                == Some(TREE_MCP_VERSION)
        {
            self.prepare_tree_mcp(row, &mut codex);
        }
        Some(codex)
    }

    fn prepare_tree_mcp(&mut self, row: &ThreadRow, codex: &mut Codex) {
        if !local_root(row) || !self.program.is_absolute() {
            return;
        }
        let Some(broker) = &mut self.tree_mcp else {
            return;
        };
        let mut server = [0; 12];
        if getrandom::fill(&mut server).is_err() {
            return;
        }
        let Ok(path) = broker.issue(row.id) else {
            tracing::warn!("the local thread tool credential could not be installed");
            return;
        };
        let server = format!("anima_thread_{}", URL_SAFE_NO_PAD.encode(server));
        codex.thread_mcp = Some(json!({
            (server): {
                "command": self.program,
                "args": ["local-thread-mcp", path],
                "startup_timeout_sec": 5,
            },
        }));
    }

    pub(super) fn revoke_tree_mcp(&mut self, id: Uuid) {
        if let Some(broker) = &mut self.tree_mcp {
            broker.revoke(id);
        }
    }

    pub(super) fn answer_tree_mcp(&self, request: thread_mcp::Request) {
        if let Some(broker) = &self.tree_mcp {
            broker.answer(request, |id| {
                let thread = self.threads.get(&id)?;
                if !self.holder.fits || !local_root(&thread.row) || !thread.thread_mcp_ready() {
                    return None;
                }
                let children = self
                    .delegated_starts
                    .children(id)
                    .filter_map(|receipt| {
                        let child = self.threads.get(&receipt.child)?;
                        (child.row.lineage.is_none() && child.row.provider_address.is_none())
                            .then_some((receipt.child, child.row.state))
                    })
                    .collect();
                Some((thread.row.state, children))
            });
        }
    }
}

fn local_root(row: &ThreadRow) -> bool {
    row.program == Program::Codex
        && row.state != RunState::Stopped
        && row.lineage.is_none()
        && row.provider_address.is_none()
}
