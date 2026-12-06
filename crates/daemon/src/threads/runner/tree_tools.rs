//! Authorize the thread tool only for freshly started, non-managed Codex roots.

use std::path::Path;

use agent_threads::control::{Outcome, Reply, RunState, ThreadRow};
use agent_threads::drive::Program;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;
use uuid::Uuid;

use super::{
    Runner,
    codex::{Codex, TREE_MCP_VERSION},
    log::Kind,
    socket,
    start::{NewThread, delegated::ChildBrief},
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

    pub(super) async fn answer_tree_mcp(&mut self, request: thread_mcp::Request) {
        let Some((actor, operation, result)) = self
            .tree_mcp
            .as_ref()
            .and_then(|broker| broker.authorize(request))
        else {
            return;
        };
        let Some(thread) = self.threads.get(&actor) else {
            return;
        };
        if !self.holder.fits || !local_root(&thread.row) || !thread.thread_mcp_ready() {
            return;
        }
        match operation {
            thread_mcp::Operation::Children => {
                let children: Vec<_> = self
                    .delegated_starts
                    .children(actor)
                    .filter_map(|receipt| {
                        let child = self.threads.get(&receipt.child)?;
                        (child.row.lineage.is_none() && child.row.provider_address.is_none())
                            .then(|| json!({"id": receipt.child, "state": child.row.state}))
                    })
                    .collect();
                let body = json!({ "thread": {"id": actor, "state": thread.row.state}, "children": children });
                let _ = result.send(Some(body));
            }
            thread_mcp::Operation::Start { request, brief } => {
                let (back, mut returns) = socket::internal_caller();
                self.note(
                    Kind::Start,
                    Some(actor),
                    "scoped agent requested a delegated child",
                );
                if let Err(why) = self
                    .start_child(
                        ChildBrief {
                            parent: actor,
                            request,
                            brief,
                        },
                        back.clone(),
                    )
                    .await
                {
                    self.answer_call(&back, Some(actor), Outcome::Refused { why });
                }
                tokio::spawn(async move {
                    let reply =
                        returns
                            .recv()
                            .await
                            .and_then(|frame| {
                                match serde_json::from_str::<Reply>(&frame).ok()? {
                                    Reply::Done { result, .. } => serde_json::to_value(result).ok(),
                                    Reply::Update(_) => None,
                                }
                            });
                    let _ = result.send(reply);
                });
            }
        }
    }
}

fn local_root(row: &ThreadRow) -> bool {
    row.program == Program::Codex
        && row.state != RunState::Stopped
        && row.lineage.is_none()
        && row.provider_address.is_none()
}
