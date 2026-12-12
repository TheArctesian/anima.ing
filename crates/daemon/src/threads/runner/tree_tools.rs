//! The tools of a tree (TH82, THR-069 to THR-072, THR-110): the runner gives them to the
//! program of each local thread that it started, bound to that thread by its credential. A call
//! can name only a thread of its own tree; a stop, only a thread below it.

mod children;
mod letters;
mod reads;

use std::collections::BTreeMap;
use std::path::Path;

use agent_threads::control::{Action, Outcome, Refusal, RunState, ThreadRow};
use agent_threads::drive::Program;
use agent_threads::tree::{Forest, Mailbox, Rates, TreeCall};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Runner,
    codex::{Codex, TREE_MCP_VERSION},
    log::Kind,
    start::NewThread,
    thread_mcp,
};

/// What the log of the runner names as the source of a call of a tool of a tree (THR-044).
const SOURCE: &str = "tool of a tree";

/// The state of the trees of the runner: the broker of the credentials, the letters between
/// threads and the rate of each tree.
#[derive(Default)]
pub(super) struct Tree {
    pub broker: Option<thread_mcp::Broker>,
    pub mail: Mailbox,
    rates: Rates,
    /// The turns that ended of each thread since the runner started, for the envelope.
    turns: BTreeMap<Uuid, u64>,
}

impl Tree {
    /// The trees of a record: its letters; the rate starts again.
    pub(super) fn restored(mail: Mailbox) -> Self {
        Self {
            mail,
            ..Self::default()
        }
    }

    /// A turn of `thread` ended.
    pub(super) fn turn_ended(&mut self, thread: Uuid) {
        *self.turns.entry(thread).or_default() += 1;
    }
}

/// Whether a thread gets the tools of its tree: a local start of Claude Code or Codex that is
/// not a side chat and not on a route of a provider, while its program runs.
fn tree_capable(row: &ThreadRow) -> bool {
    matches!(row.program, Program::Codex | Program::ClaudeCode)
        && row.state != RunState::Stopped
        && row.lineage.is_none()
        && row.provider_address.is_none()
}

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
        if !tree_capable(row) || !self.program.is_absolute() {
            return;
        }
        let Some(server) = server_name() else {
            return;
        };
        let Some(broker) = &mut self.tree.broker else {
            return;
        };
        let Ok((issued, _)) = broker.issue(row.id, None) else {
            tracing::warn!("the local thread tool credential could not be installed");
            return;
        };
        codex.thread_mcp = Some(json!({
            (server): {
                "command": self.program,
                "args": ["local-thread-mcp", issued.credential],
                "startup_timeout_sec": 5,
            },
        }));
    }

    /// The file of the MCP configuration of a new Claude Code thread, with a credential of its
    /// own (`--mcp-config`); none for a thread that does not get the tools of its tree.
    pub(super) fn claude_tree_config(
        &mut self,
        id: Uuid,
        new: &NewThread,
    ) -> Option<std::path::PathBuf> {
        let eligible = new.program == Program::ClaudeCode
            && new.managed_id.is_none()
            && new.side_chat.is_none()
            && new.provider_address.is_none()
            && self.program.is_absolute();
        if !eligible {
            return None;
        }
        let server = server_name()?;
        let program = self.program.clone();
        let config = move |credential: &Path| {
            json!({ "mcpServers": { (server.clone()): {
                "type": "stdio",
                "command": program,
                "args": ["local-thread-mcp", credential],
            }}})
        };
        let broker = self.tree.broker.as_mut()?;
        if let Ok((_, config)) = broker.issue(id, Some(&config)) {
            config
        } else {
            tracing::warn!("the local thread tool credential could not be installed");
            None
        }
    }

    pub(super) fn revoke_tree_mcp(&mut self, id: Uuid) {
        if let Some(broker) = &mut self.tree.broker {
            broker.revoke(id);
        }
    }

    /// A call of the person on a tree: its letters, or the end of its hold.
    pub(super) fn tree_call(&mut self, action: &Action) -> Outcome {
        match action {
            Action::Letters { thread } => self.letters_of(*thread),
            Action::ReleaseTree { thread } => self.release_call(*thread),
            _ => Outcome::Refused {
                why: Refusal::BadValue,
            },
        }
    }

    /// The forest of the threads of the runner.
    fn forest(&self) -> Forest {
        Forest::of(
            self.threads
                .values()
                .map(|thread| (thread.row.id, thread.row.parent)),
        )
    }

    /// Answers one call of a tool of a tree, once. The credential named `actor`; the call is
    /// answered only while that thread may use the tools of its tree.
    pub(super) async fn answer_tree_mcp(&mut self, request: thread_mcp::Request) {
        let thread_mcp::Request {
            actor,
            call,
            answer,
        } = request;
        let ready = self.holder.fits
            && self.threads.get(&actor).is_some_and(|thread| {
                tree_capable(&thread.row)
                    && (thread.row.program != Program::Codex || thread.thread_mcp_ready())
            });
        if !ready {
            let _ = answer.send(Err(thread_mcp::UNAVAILABLE.to_owned()));
            return;
        }
        let result = match call {
            TreeCall::Children => Ok(self.children_of(actor)),
            TreeCall::Read { thread } => self.read_thread(actor, thread),
            TreeCall::Send { to, kind, text } => self.post_letter(actor, (to, kind), &text),
            TreeCall::Stop { thread } => self.stop_below(actor, thread).await,
            start @ TreeCall::Start { .. } => {
                self.start_child(actor, start, answer).await;
                return;
            }
        };
        if let Err(words) = &result {
            self.note_from(SOURCE, (Kind::Refusal, Some(actor)), refusal_line(words));
        }
        let _ = answer.send(result);
    }
}

/// A short, fixed line of the log for a refusal; the words of the agent are never logged.
fn refusal_line(words: &str) -> &'static str {
    if words.contains("tree") {
        "a tool of a tree named a thread outside its tree"
    } else {
        "a tool of a tree was refused"
    }
}

/// A random name for the server of one thread, which a file of a project cannot guess.
fn server_name() -> Option<String> {
    let mut bytes = [0; 12];
    getrandom::fill(&mut bytes).ok()?;
    Some(format!("anima_thread_{}", URL_SAFE_NO_PAD.encode(bytes)))
}

/// The words of a refusal of a call that names a thread outside the tree of the caller: the same
/// for a thread that does not exist, so that a call learns nothing of the other trees.
const OUTSIDE: &str = "That thread is not in your tree.";

/// The JSON of a refusal or of a result.
type Answer = Result<Value, String>;
