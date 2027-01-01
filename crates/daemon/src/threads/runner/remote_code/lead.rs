//! The tools of the lead of a workstream (WKS-014, K10 Section 6.5 E). Only a launch whose
//! reservation says `tools: workstream` gets a credential of them; each call goes to the hub with
//! the thread of that credential. No name, argument or answer of a call goes to a log (LOG-007).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use agent_threads::control::RunState;
use agent_threads::drive::Program;
use agent_threads::lead::LeadCall;
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use uuid::Uuid;

use super::super::{
    Runner, codex::supports_tree_mcp, login, silence, thread_mcp, tree_tools::server_name,
};
use super::{Event, polling::enrolled};
use crate::hub::answer::{Answer, Cause};
use crate::remote_code::{
    delivery::{Delivery, LeadReply},
    launch::Reservation,
    policy::Refusal,
    wire::{DispatchRequest, LaunchParameters},
};
use daemon_core::wire::RefusalCode;

/// The start of the name of the MCP server of a lead.
const SERVER: &str = "anima_workstream_";
/// The longest that one call waits, for its turn, for the hub and for its one repeat.
const RELAY_TIME: Duration = Duration::from_secs(30);

const NOT_LEAD: &str = "This run does not lead a workstream now. Do not use these tools again: end your turn and say so.";
const TOO_MANY: &str = "Too many calls in one minute. Wait one minute, then repeat this call with the same arguments and the same key.";
const NO_ANSWER: &str = "Anima did not answer, so it is not known whether this call was done. Repeat it with the same arguments and the same key: a repeat is safe. If that fails too, end your turn and say so.";
const BAD_ANSWER: &str = "The answer of Anima did not read. Read the workstream again before you repeat this call, and repeat it only with the same key.";

/// The credentials of the leads of this runner and their calls that wait for the hub.
pub(in crate::threads::runner) struct Lead {
    pub broker: Option<thread_mcp::Broker<LeadCall>>,
    /// The broker takes at most 8 calls at one time, and gives up on each after this runner does.
    calls: JoinSet<()>,
    /// One call of this device goes to the hub at a time, in the order they came: the hub refuses
    /// a burst of one address with 503.
    turn: Arc<Semaphore>,
    most_wait: Duration,
}

impl Default for Lead {
    fn default() -> Self {
        Self {
            broker: None,
            calls: JoinSet::new(),
            turn: Arc::new(Semaphore::new(1)),
            most_wait: RELAY_TIME,
        }
    }
}

impl Lead {
    pub(in crate::threads::runner) fn revoke(&mut self, thread: Uuid) {
        if let Some(broker) = &mut self.broker {
            broker.revoke(thread);
        }
    }

    pub(in crate::threads::runner) fn close(&mut self) {
        self.broker = None;
        self.calls.abort_all();
    }

    /// The file of the MCP configuration of a lead in Claude Code, with a new credential.
    fn claude_config(&mut self, thread: Uuid, adapter: &Path) -> Option<PathBuf> {
        let server = server_name(SERVER)?;
        let config = |credential: &Path| {
            json!({ "mcpServers": { (server.clone()): {
                "type": "stdio",
                "command": adapter,
                "args": ["local-thread-mcp", credential],
            }}})
        };
        self.issue(thread, Some(&config))?.1
    }

    /// The MCP server of a lead in Codex, with a new credential.
    fn codex_server(&mut self, thread: Uuid, adapter: &Path) -> Option<Value> {
        let server = server_name(SERVER)?;
        let (issued, _) = self.issue(thread, None)?;
        Some(json!({ (server): {
            "command": adapter,
            "args": ["local-thread-mcp", issued.credential],
            // Codex asks for the tools in this time, and the hub gives them.
            "startup_timeout_sec": RELAY_TIME.as_secs() + 5,
        }}))
    }

    /// The one live credential of `thread`: a launch that is tried again ends the one before it.
    fn issue(
        &mut self,
        thread: Uuid,
        config: Option<&dyn Fn(&Path) -> Value>,
    ) -> Option<(thread_mcp::Issued, Option<PathBuf>)> {
        let broker = self.broker.as_mut()?;
        broker.revoke(thread);
        broker
            .issue(thread, config)
            .inspect_err(|_| tracing::warn!("the credential of a lead could not be installed"))
            .ok()
    }

    /// Sends one call to the hub, away from the loop of the runner, and gives its answer back.
    fn relay(
        &mut self,
        request: thread_mcp::Request<LeadCall>,
        delivery: impl Future<Output = Option<Delivery>> + Send + 'static,
    ) {
        while self.calls.try_join_next().is_some() {}
        let (turn, most_wait) = (Arc::clone(&self.turn), self.most_wait);
        self.calls.spawn(async move {
            let asked = async {
                // The turn is never closed, so an error has no call to stop.
                let _turn = turn.acquire().await;
                match delivery.await {
                    Some(delivery) => said(delivery.lead_call(request.actor, &request.call).await),
                    None => Err(NO_ANSWER.to_owned()),
                }
            };
            let answer = tokio::time::timeout(most_wait, asked).await;
            // An adapter that ended does not need the answer.
            let _ = request
                .answer
                .send(answer.unwrap_or_else(|_| Err(NO_ANSWER.to_owned())));
        });
    }
}

/// What the program reads for the answer of the hub: its words, or one fixed sentence that says
/// what to do.
fn said(answer: Answer<LeadReply>) -> thread_mcp::Answer {
    let words = match answer {
        Answer::Accepted(LeadReply::Tools(list)) => return Ok(list),
        Answer::Accepted(LeadReply::Said { content, refused }) => {
            return if refused {
                Err(content)
            } else {
                Ok(Value::String(content))
            };
        }
        Answer::Refused(RefusalCode::NotHolder) | Answer::Failed(Cause::Status(404)) => NOT_LEAD,
        Answer::Failed(Cause::Status(429)) => TOO_MANY,
        Answer::Failed(
            Cause::Network
            | Cause::Timeout
            | Cause::NotTheLink
            | Cause::Unsigned
            | Cause::Status(500..=599),
        )
        | Answer::Refused(
            RefusalCode::Unavailable
            | RefusalCode::TokenRefused
            | RefusalCode::WrongDevice
            | RefusalCode::SignatureRefused,
        ) => NO_ANSWER,
        Answer::Refused(_) | Answer::Failed(_) => BAD_ANSWER,
    };
    Err(words.to_owned())
}

/// Whether `program` can lead: Claude Code, and a Codex whose `--version` said a proved version.
fn proved(program: Program, version: Option<&str>) -> Result<(), Refusal> {
    let proved = match program {
        Program::ClaudeCode => true,
        Program::Codex => version
            .and_then(|version| version.strip_prefix("codex-cli "))
            .is_some_and(supports_tree_mcp),
        Program::Grok | Program::Copilot | Program::Opencode => false,
    };
    proved.then_some(()).ok_or(Refusal::ProgramNotPermitted)
}

impl Runner {
    /// Whether the launch of `saved` may start: always, unless it is a lead that would have no
    /// tools. `None` while the copy of Codex is asked for its version; then the launch goes on at
    /// [`Self::lead_version`].
    pub(super) fn may_lead(&mut self, saved: &Reservation) -> Option<Result<(), Refusal>> {
        let parameters = saved.parameters();
        if parameters.tools.is_none() {
            return Some(Ok(()));
        }
        let program = parameters.program;
        if self.remote.lead.broker.is_none() || !self.program.is_absolute() {
            return Some(Err(Refusal::ProgramNotPermitted));
        }
        if program != Program::Codex {
            return Some(proved(program, None));
        }
        let Some(path) = login::find(program, &self.env, login::executable, login::trusted) else {
            return Some(Err(Refusal::ProgramNotPermitted));
        };
        if self.silence.kept(&path).is_some() {
            return Some(proved(program, self.silence.version(&path)));
        }
        self.ask_lead_version(*saved.request(), path);
        None
    }

    /// Asks away from the loop of the runner: a busy computer can take two minutes to answer.
    fn ask_lead_version(&self, request: DispatchRequest, path: PathBuf) {
        let Some(sender) = self.remote.events.clone() else {
            return;
        };
        let env = login::with_folder_of(self.env.clone(), &path);
        let connection = self.remote.connection;
        tokio::spawn(async move {
            let load = silence::load().await;
            let answers = silence::ask(path, Vec::new(), env, load).await;
            // A runner that ended does not need the answer.
            let _ = sender
                .send(Event::LeadVersion {
                    connection,
                    request,
                    answers,
                })
                .await;
        });
    }

    /// The copy of the program of the lead of `request` was asked: its launch goes on, or it is
    /// refused when the copy said nothing.
    pub(super) async fn lead_version(
        &mut self,
        connection: u64,
        request: DispatchRequest,
        answers: &silence::Answers,
    ) {
        self.silence.keep(answers);
        if connection != self.remote.connection || self.remote.active != Some(request) {
            return;
        }
        if answers.copies.iter().any(|(_, version)| version.is_some()) {
            self.remote_reserved(request).await;
        } else {
            self.remote_refuse(request, Refusal::ProgramNotPermitted)
                .await;
        }
    }

    /// The MCP configuration of the start of `thread`: a file for a lead in Claude Code, else none.
    pub(super) fn lead_config(
        &mut self,
        thread: Uuid,
        parameters: &LaunchParameters,
    ) -> Result<Option<PathBuf>, Refusal> {
        if parameters.tools.is_none() || parameters.program != Program::ClaudeCode {
            return Ok(None);
        }
        self.remote
            .lead
            .claude_config(thread, &self.program)
            .map(Some)
            .ok_or(Refusal::ProgramNotPermitted)
    }

    /// Gives a lead in Codex its server just before the handshake, also when this runner started
    /// again since the launch. False when a lead would have no tools.
    pub(super) fn lead_server(&mut self, thread: Uuid, parameters: &LaunchParameters) -> bool {
        if parameters.tools.is_none() || parameters.program != Program::Codex {
            return true;
        }
        let Some(server) = self.remote.lead.codex_server(thread, &self.program) else {
            return false;
        };
        self.threads
            .get_mut(&thread)
            .is_some_and(|thread| thread.take_lead_server(server))
    }

    /// Sends a call of a live credential to the hub. A lead asks for its tools before its thread
    /// is ready, so only a thread that stopped is refused.
    pub(in crate::threads::runner) fn answer_lead_mcp(
        &mut self,
        request: thread_mcp::Request<LeadCall>,
    ) {
        let runs = self
            .threads
            .get(&request.actor)
            .is_some_and(|thread| thread.row.state != RunState::Stopped);
        if !runs {
            let _ = request.answer.send(Err(thread_mcp::UNAVAILABLE.to_owned()));
            return;
        }
        let home = self.remote_home();
        self.remote.lead.relay(request, enrolled(home));
    }
}

#[cfg(test)]
mod tests;
