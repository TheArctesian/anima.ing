//! Authorize the thread tool only for freshly started, non-managed Codex roots.

use std::path::Path;

use agent_threads::control::{Outcome, Refusal, Reply, RunState, ThreadRow};
use agent_threads::drive::Program;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Runner,
    codex::{Codex, TREE_MCP_VERSION},
    log::Kind,
    socket,
    start::{NewThread, delegated::ChildBrief},
    thread_mcp,
};

type TreeReply = tokio::sync::oneshot::Sender<Option<Value>>;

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
            && new.writable_fork.is_none()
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
                    .filter_map(|receipt| self.direct_child(actor, receipt.child))
                    .map(child_fact)
                    .collect();
                let body = json!({ "thread": {"id": actor, "state": thread.row.state}, "children": children });
                let _ = result.send(Some(body));
            }
            thread_mcp::Operation::Read { child } => {
                let reply = self
                    .direct_child(actor, child)
                    .map(|row| {
                        json!({
                            "child": child_fact(row),
                            "last_report": self.delegated_reports.last(actor, child)
                        })
                    })
                    .or_else(refused_child);
                let _ = result.send(reply);
            }
            thread_mcp::Operation::Report { words } => {
                let reply = self.report_to_parent(actor, words);
                let _ = result.send(Some(reply));
            }
            thread_mcp::Operation::Stop { child } => {
                self.stop_tree_child(actor, child, result).await;
            }
            thread_mcp::Operation::Start { request, brief } => {
                self.start_tree_child(
                    ChildBrief {
                        parent: actor,
                        request,
                        brief,
                    },
                    result,
                )
                .await;
            }
        }
    }

    async fn start_tree_child(&mut self, launch: ChildBrief, result: TreeReply) {
        let actor = launch.parent;
        let (back, returns) = socket::internal_caller();
        self.note(
            Kind::Start,
            Some(actor),
            "scoped agent requested a delegated child",
        );
        if let Err(why) = self.start_child(launch, back.clone()).await {
            self.answer_call(&back, Some(actor), Outcome::Refused { why });
        }
        forward_reply(returns, result);
    }

    async fn stop_tree_child(&mut self, actor: Uuid, child: Uuid, result: TreeReply) {
        let Some(row) = self.direct_child(actor, child) else {
            let _ = result.send(refused_child());
            return;
        };
        if row.state == RunState::Stopped {
            let _ = result.send(Some(
                json!({ "outcome": "already_stopped", "child": child }),
            ));
            return;
        }
        let (back, returns) = socket::internal_caller();
        self.note(
            Kind::Stop,
            Some(actor),
            "scoped agent requested a direct child stop",
        );
        if let Err(why) = self.stop(child, back.clone()).await {
            self.answer_call(&back, Some(child), Outcome::Refused { why });
        }
        forward_reply(returns, result);
    }

    fn direct_child(&self, actor: Uuid, child: Uuid) -> Option<&ThreadRow> {
        if self.delegated_starts.owner_of(child) != Some(actor) {
            return None;
        }
        let row = &self.threads.get(&child)?.row;
        (row.lineage.is_none() && row.provider_address.is_none()).then_some(row)
    }
}

fn child_fact(row: &ThreadRow) -> Value {
    json!({"id": row.id, "state": row.state})
}

fn refused_child() -> Option<Value> {
    serde_json::to_value(Outcome::Refused {
        why: Refusal::UnknownThread,
    })
    .ok()
}

fn forward_reply(mut returns: tokio::sync::mpsc::Receiver<String>, result: TreeReply) {
    tokio::spawn(async move {
        let reply = returns.recv().await.and_then(|frame| {
            match serde_json::from_str::<Reply>(&frame).ok()? {
                Reply::Done { result, .. } => serde_json::to_value(result).ok(),
                Reply::Update(_) => None,
            }
        });
        let _ = result.send(reply);
    });
}

fn local_root(row: &ThreadRow) -> bool {
    row.program == Program::Codex
        && row.state != RunState::Stopped
        && row.lineage.is_none()
        && row.provider_address.is_none()
}
