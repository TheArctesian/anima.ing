//! The tools of a tree (TH82, THR-069 to THR-072, THR-110): the runner gives them to the
//! program of each local thread that it started, bound to that thread by its credential. A call
//! can name only a thread of its own tree; a stop, only a thread below it.

mod checks;
mod children;
mod ends;
mod letters;
mod limits;
mod reads;
mod reports;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use agent_threads::control::{Action, Outcome, Refusal, RunState, ThreadRow};
use agent_threads::drive::Program;
use agent_threads::tree::{DoneCheck, Forest, Mailbox, Rates, TreeCall};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::{
    Runner,
    codex::{Codex, ThreadMcp, supports_tree_mcp},
    log::Kind,
    start::NewThread,
    thread_mcp,
};

/// What the log of the runner names as the source of a call of a tool of a tree (THR-044).
const SOURCE: &str = "tool of a tree";

pub(super) use reports::Checked;
pub use reports::DueReport;

/// The most reports whose checks run at one time, one for each child: the room of the channel
/// of their ends.
const CHECKS_AT_ONCE: usize = 16;

/// What the record keeps of the trees besides their letters (TH83, TH84).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    /// The starts of agents that wait for the person at a soft limit (THR-114).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<limits::WaitingStart>,
    /// The turns that ended of each thread: kept, so that a report after a restart never takes
    /// the number of a turn before it (TH84).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub turns: BTreeMap<Uuid, u64>,
    /// The checks of "done" that the brief of each child names (THR-202).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub done: BTreeMap<Uuid, Vec<DoneCheck>>,
    /// The reports that wait for their checks, oldest first.
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    pub due: VecDeque<DueReport>,
    /// When the person last approved the work of each child.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub approved: BTreeMap<Uuid, DateTime<Utc>>,
    /// When each child last made a report.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reported: BTreeMap<Uuid, DateTime<Utc>>,
}

impl Saved {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// This record with each entry of a thread that the runner no longer keeps let go.
    #[must_use]
    pub(super) fn of_known(&self, known: &BTreeSet<Uuid>) -> Self {
        let mut kept = self.clone();
        kept.waiting.retain(|start| known.contains(&start.parent));
        kept.turns.retain(|id, _| known.contains(id));
        kept.done.retain(|id, _| known.contains(id));
        kept.due.retain(|due| known.contains(&due.child));
        kept.approved.retain(|id, _| known.contains(id));
        kept.reported.retain(|id, _| known.contains(id));
        kept
    }
}

/// The state of the trees of the runner: the broker of the credentials, the letters between
/// threads, the rate of each tree, what the record keeps of them, and the checks of reports
/// that run. The tasks of the checks end with the runner.
pub(super) struct Tree {
    pub broker: Option<thread_mcp::Broker<TreeCall>>,
    pub mail: Mailbox,
    rates: Rates,
    saved: Saved,
    /// The children whose report is being checked now.
    checking: BTreeSet<Uuid>,
    checked: mpsc::Sender<Checked>,
    /// The ends of the checks of reports, for the loop of the runner.
    pub checks_done: mpsc::Receiver<Checked>,
    tasks: tokio::task::JoinSet<()>,
}

impl Tree {
    /// The trees of a record: its letters and what it keeps; the rate starts again.
    pub(super) fn restored(mail: Mailbox, saved: Saved) -> Self {
        let (checked, checks_done) = mpsc::channel(CHECKS_AT_ONCE);
        Self {
            broker: None,
            mail,
            rates: Rates::default(),
            saved,
            checking: BTreeSet::new(),
            checked,
            checks_done,
            tasks: tokio::task::JoinSet::new(),
        }
    }

    /// What the record keeps of the trees of the threads in `known`.
    pub(super) fn saved(&self, known: &BTreeSet<Uuid>) -> Saved {
        self.saved.of_known(known)
    }
}

impl Default for Tree {
    fn default() -> Self {
        Self::restored(Mailbox::default(), Saved::default())
    }
}

/// Direct and local-model threads can delegate while running. Side chats and the
/// vendor pass-through relay do not get tree tools.
fn tree_capable(row: &ThreadRow) -> bool {
    matches!(row.program, Program::Codex | Program::ClaudeCode)
        && row.state != RunState::Stopped
        && row.lineage.is_none()
        && (row.provider_address.is_none() || row.uses_local_model())
}

impl Runner {
    /// The broker of the tools behind `door`; none for a runner that does not serve a person.
    pub(super) fn open_broker<C: Send + 'static>(
        &self,
        door: &'static thread_mcp::Door<C>,
        person_socket: bool,
    ) -> Option<thread_mcp::Broker<C>> {
        if !person_socket || !super::serves_a_person(self.dir.parent().unwrap_or(&self.dir)) {
            return None;
        }
        thread_mcp::Broker::bind(&self.dir, door)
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
                .is_some_and(supports_tree_mcp)
        {
            self.prepare_tree_mcp(row, &mut codex);
        }
        Some(codex)
    }

    fn prepare_tree_mcp(&mut self, row: &ThreadRow, codex: &mut Codex) {
        if !tree_capable(row) || !self.program.is_absolute() {
            return;
        }
        let Some(server) = server_name(TREE_SERVER) else {
            return;
        };
        let Some(broker) = &mut self.tree.broker else {
            return;
        };
        let Ok((issued, _)) = broker.issue(row.id, None) else {
            tracing::warn!("the local thread tool credential could not be installed");
            return;
        };
        codex.thread_mcp = Some(ThreadMcp {
            config: json!({
                (server): {
                    "command": self.program,
                    "args": ["local-thread-mcp", issued.credential],
                    "startup_timeout_sec": 5,
                },
            }),
            required: false,
        });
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
            && new.provider_address != Some(agent_threads::control::ProviderAddress::Relay)
            && self.program.is_absolute();
        if !eligible {
            return None;
        }
        let server = server_name(TREE_SERVER)?;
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

    /// Keeps the checks of "done" of the brief of the new child `id` (THR-202).
    pub(super) fn tree_start_kept(&mut self, id: Uuid, tree: &super::start::TreeStart) {
        if !tree.done.is_empty() {
            self.tree.saved.done.insert(id, tree.done.clone());
        }
    }

    /// Ends the credentials of the thread `id`: those of its tree and those of a lead.
    pub(super) fn revoke_thread_mcp(&mut self, id: Uuid) {
        if let Some(broker) = &mut self.tree.broker {
            broker.revoke(id);
        }
        self.remote.lead.revoke(id);
    }

    /// A call of the person on a tree: its letters, the end of its hold, the answer at a soft
    /// limit, or the approval of the work of a child.
    pub(super) async fn tree_call(&mut self, action: &Action) -> Outcome {
        match action {
            Action::Letters { thread } => self.letters_of(*thread),
            Action::ReleaseTree { thread } => self.release_call(*thread),
            Action::AnswerLimit { thread, raise } => self.answer_limit(*thread, *raise).await,
            Action::ApproveDone { thread } => self.approve_done(*thread),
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
    pub(super) async fn answer_tree_mcp(&mut self, request: thread_mcp::Request<TreeCall>) {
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
    if words == OUTSIDE {
        "a tool of a tree named a thread outside its tree"
    } else {
        "a tool of a tree was refused"
    }
}

/// The start of the name of the server of the tools of a tree.
const TREE_SERVER: &str = "anima_thread_";

/// A random name for the server of one thread, which a file of a project cannot guess.
pub(super) fn server_name(start: &str) -> Option<String> {
    let mut bytes = [0; 12];
    getrandom::fill(&mut bytes).ok()?;
    Some(format!("{start}{}", URL_SAFE_NO_PAD.encode(bytes)))
}

/// The words of a refusal of a call that names a thread outside the tree of the caller: the same
/// for a thread that does not exist, so that a call learns nothing of the other trees.
const OUTSIDE: &str = "That thread is not in your tree.";

/// The JSON of a refusal or of a result.
type Answer = Result<Value, String>;
