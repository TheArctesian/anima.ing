//! The session of a thread whose program speaks ACP. No prompt goes before the program took the
//! model and the effort that the start names.
use agent_threads::control::ThreadRow;
use agent_threads::drive::acp::{AcpAgent, Setting, Setup};
use agent_threads::drive::{DriveEvent, Model, ProgramRequestId, Prompt, TurnOutcome};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::start::hook_files;

mod late;
mod links;
mod stops;
use late::Late;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Saved {
    pub session: Option<String>,
    pub turn: Option<String>,
    pub last: u64,
    pub ready: bool,
    pub setup: Option<String>,
    /// The program confirmed the mode as an option of its session, so each later answer about its
    /// options must still hold it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub steady: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Late::is_empty")]
    pub late: Late,
}

#[derive(Debug)]
pub struct Acp {
    agent: &'static AcpAgent,
    pub saved: Saved,
    row: ThreadRow,
    first: Option<Prompt>,
    pub writes: Vec<String>,
    pub failed: bool,
    /// The program as a terminal names it, for the words about a sign-in.
    named: String,
}

impl Acp {
    pub fn new(agent: &'static AcpAgent, row: &ThreadRow) -> Self {
        Self {
            agent,
            saved: Saved::default(),
            row: row.clone(),
            first: None,
            writes: Vec::new(),
            failed: false,
            named: agent.name.to_owned(),
        }
    }

    pub fn name(&self) -> &'static str {
        self.agent.name
    }

    pub fn agent(&self) -> &'static AcpAgent {
        self.agent
    }

    /// The session is not ready or a turn runs: no prompt and no change can go.
    pub fn busy(&self) -> bool {
        !self.saved.ready || self.saved.turn.is_some()
    }

    pub fn begin(&mut self, prompt: &Prompt) -> String {
        self.first = Some(prompt.clone());
        self.asks(Setup::Initialize);
        self.agent.initialize()
    }

    pub fn prompt(&mut self, prompt: &Prompt) -> Vec<String> {
        let Some(session) = &self.saved.session else {
            return Vec::new();
        };
        self.saved.last += 1;
        let line = self.agent.prompt(self.saved.last, session, prompt);
        self.saved.turn = Some(self.agent.turn_id(self.saved.last));
        vec![line]
    }

    pub fn cancel(&mut self) -> Vec<String> {
        self.first = None;
        self.saved
            .session
            .as_deref()
            .map(|session| self.agent.cancel(session))
            .into_iter()
            .collect()
    }

    pub fn read(&mut self, line: &[u8]) -> Vec<DriveEvent> {
        let value = (line.len() <= agent_threads::drive::MAX_LINE)
            .then(|| serde_json::from_slice::<Value>(line).ok())
            .flatten();
        if let Some(value) = &value
            && matches!(
                value["method"].as_str(),
                Some("session/update" | "session/request_permission")
            )
        {
            if self.saved.session.is_none() && value.get("id").is_none() {
                return Vec::new();
            }
            // Also before the session has an ID: then no request can be of this thread.
            let session = value["params"]["sessionId"].as_str();
            if session.is_none() || session != self.saved.session.as_deref() {
                return self.failure();
            }
        }
        if let Some(stopped) = value.as_ref().and_then(|value| self.stopped(value)) {
            return self.fails(stopped);
        }
        let was_starting = self.saved.turn.is_none();
        let mut events = Vec::new();
        for event in self.events(line, value.as_ref()) {
            match event {
                DriveEvent::Reply {
                    id: ProgramRequestId::Text(id),
                    ok,
                    result,
                } => {
                    events.extend(self.reply(&id, ok, &result));
                }
                DriveEvent::TextDelta { text } => {
                    self.saved.text.push_str(&text);
                    self.saved.text =
                        agent_threads::held(&self.saved.text, agent_threads::MAX_TEXT);
                    events.push(DriveEvent::TextDelta { text });
                }
                event @ DriveEvent::ToolCall { .. } => {
                    events.extend(self.message());
                    events.push(event);
                }
                event @ DriveEvent::Unknown {
                    stops_turn: true, ..
                } => {
                    self.failed = true;
                    events.push(event);
                }
                event => events.push(event),
            }
        }
        if was_starting && self.saved.turn.is_some() {
            events.push(DriveEvent::TurnStarted { turn: None });
        }
        events
    }

    /// The events of a line: a request names the real files behind its links, and a tool call is held
    /// until its input came.
    fn events(&mut self, line: &[u8], value: Option<&Value>) -> Vec<DriveEvent> {
        let mut events = self.agent.read(line);
        links::named(&mut events, value, &self.row.folder);
        if !self.agent.late_input {
            return events;
        }
        self.saved.late.shown(events)
    }

    fn reply(&mut self, id: &str, ok: bool, result: &Value) -> Vec<DriveEvent> {
        if self.saved.turn.as_deref() == Some(id) {
            self.saved.turn = None;
            self.saved.late.clear();
            let outcome = match (ok, result["stopReason"].as_str()) {
                (true, Some("end_turn")) => TurnOutcome::Completed,
                (true, Some("cancelled")) => TurnOutcome::Interrupted,
                _ => TurnOutcome::Failed,
            };
            let mut events: Vec<_> = self.message().into_iter().collect();
            events.push(DriveEvent::TurnEnded {
                outcome,
                source_turn: None,
                detail: None,
                refused: 0,
            });
            return events;
        }
        let Some(setup) = self.agent.setup(id) else {
            return vec![DriveEvent::Reply {
                id: ProgramRequestId::Text(id.to_owned()),
                ok,
                result: result.clone(),
            }];
        };
        if !ok || self.saved.setup.as_deref() != Some(id) {
            return self.failure();
        }
        self.saved.setup = None;
        match setup {
            Setup::Initialize => self.initialized(result),
            Setup::Session => self.session(result),
            Setup::Mode => {
                if !self.agent.keeps(&result["configOptions"], self.row.mode) {
                    return self.fails(self.mode_lost());
                }
                self.saved.steady = true;
                self.model();
                Vec::new()
            }
            Setup::Model | Setup::Effort
                if !self.agent.keeps(&result["configOptions"], self.row.mode) =>
            {
                self.fails(self.mode_lost())
            }
            Setup::Model => {
                self.effort();
                Vec::new()
            }
            Setup::Effort => {
                self.ready();
                Vec::new()
            }
        }
    }

    /// Only the answer to this request is taken next.
    fn asks(&mut self, setup: Setup) {
        self.saved.setup = Some(self.agent.setup_id(setup));
    }

    fn initialized(&mut self, result: &Value) -> Vec<DriveEvent> {
        if result["protocolVersion"] != 1 {
            return self.failure();
        }
        // The program that runs, which an update can have put in the place of the copy that the start
        // asked. It has read no folder yet.
        let version = result["agentInfo"]["version"].as_str();
        if let Some(said) = self.agent.not_measured(self.row.mode, version) {
            return self.fails(said);
        }
        let folder = self.row.folder.to_string_lossy();
        let Ok(line) = self.agent.new_session(&folder, self.row.mode) else {
            return self.failure();
        };
        self.asks(Setup::Session);
        self.writes.push(line);
        self.agent.models(result).into_iter().collect()
    }

    fn session(&mut self, result: &Value) -> Vec<DriveEvent> {
        let Some(id) = result["sessionId"]
            .as_str()
            .filter(|id| !id.is_empty() && id.len() <= 1024)
        else {
            return self.failure();
        };
        // The program read its hooks when it opened the session, so a file that came after the check
        // of the start is here now, and no prompt went yet (THR-357).
        if let Some(said) = hook_files::refusal(self.agent, self.row.mode, &self.row.folder) {
            return self.fails(said);
        }
        self.saved.session = Some(id.to_owned());
        let event = DriveEvent::Session {
            id: id.to_owned(),
            model: self.row.model.clone().or_else(|| {
                let named = result["models"]["currentModelId"].as_str()?;
                Model::new(named)
                    .ok()
                    .map(|model| model.as_str().to_owned())
            }),
            mode: None,
        };
        if let Some(line) = self.agent.set_mode(id, self.row.mode) {
            self.writes.push(line);
            self.asks(Setup::Mode);
        } else {
            self.model();
        }
        let models = self
            .agent
            .models_in_session
            .then(|| self.agent.models(result))
            .flatten();
        std::iter::once(event).chain(models).collect()
    }

    fn model(&mut self) {
        if let Some(model) = self.row.model.clone() {
            self.sets(Setup::Model, Setting::Model(&model));
        } else {
            self.effort();
        }
    }

    fn effort(&mut self) {
        if let Some(effort) = self.row.effort {
            self.sets(Setup::Effort, Setting::Effort(effort));
        } else {
            self.ready();
        }
    }

    fn sets(&mut self, setup: Setup, setting: Setting<'_>) {
        let Some(session) = &self.saved.session else {
            return;
        };
        let id = self.agent.setup_id(setup);
        self.writes
            .push(self.agent.configure(&id, session, setting));
        self.asks(setup);
    }

    fn ready(&mut self) {
        self.saved.ready = true;
        if let Some(prompt) = self.first.take() {
            let lines = self.prompt(&prompt);
            self.writes.extend(lines);
        }
    }

    fn message(&mut self) -> Option<DriveEvent> {
        (!self.saved.text.is_empty()).then(|| DriveEvent::Message {
            text: std::mem::take(&mut self.saved.text),
            parent: None,
        })
    }

    fn failure(&mut self) -> Vec<DriveEvent> {
        let name = self.agent.name;
        self.fails(format!(
            "{name} did not complete the expected session exchange. The thread stopped; check the selected model, effort and {name} sign-in."
        ))
    }

    fn fails(&mut self, text: String) -> Vec<DriveEvent> {
        self.failed = true;
        self.first = None;
        vec![DriveEvent::Notice { text }]
    }
}
