//! The control of a session by a person (K12 Sections 7.3 and 7.4, TH210, R-780):
//! the offer that the run sends, and the commands `prompt`, `answer` and `stop` of K10 Section
//! 6.5 D, checked against that offer (the live process, request and revision of K10 Section 6.5
//! C) before a line goes to the program. Pure: the drive gives it the events of the program and
//! the payloads of the hub, and writes the lines that it gives.
//!
//! A payload comes from the network: it is parsed with each unknown member refused, and an ID or
//! a prompt over its bound is refused. The run answers no request by itself (THR-275, THR-031);
//! only a person's `answer` does. [`agent_threads::offer`] maps a request to the offer.

use agent_threads::drive::{
    Answer as ProgramAnswer, ClaudeInput, CodexInput, CodexTurn, DriveEvent, Prompt, Request,
    TurnSettings,
};
use agent_threads::offer::{self, Answer, Request as Offered};
use anima_runner_channel::message::Program;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

/// The longest prompt of a command (K10 Section 6.5 D: 64 KiB, as `startAgentThread`).
pub const PROMPT_MOST: usize = 64 * 1024;
/// The requests that the offer lists at most; a later one waits until one closes.
pub const OPEN_MOST: usize = 16;
/// The first JSON-RPC ID of a call of a person to Codex; the start uses 1 to 3.
const FIRST_CALL: i64 = 100;

/// A payload of K10 Section 6.5 D, as the hub sends it in `command`.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Payload {
    Prompt {
        prompt: String,
    },
    Answer {
        process: String,
        revision: i64,
        request: String,
        answer: Answer,
    },
    Stop {
        target: Target,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Target {
    Interrupt { process: String, turn: String },
    End { process: String },
}

/// What a command does: the lines for the program, the result of K12 Section 7.4 (`Err` holds
/// the cause of a refusal, `None` for a payload that does not parse), and whether the run ends.
#[derive(Debug, PartialEq, Eq)]
pub struct Applied {
    pub lines: Vec<String>,
    pub result: Result<(), Option<&'static str>>,
    pub end: bool,
}

impl Applied {
    fn refused(cause: Option<&'static str>) -> Self {
        Self {
            lines: Vec::new(),
            result: Err(cause),
            end: false,
        }
    }

    fn write(line: String) -> Self {
        Self {
            lines: vec![line],
            result: Ok(()),
            end: false,
        }
    }
}

struct Open {
    id: String,
    request: Request,
    answering: bool,
}

/// The state of a session that its offer shows.
pub struct Control {
    program: Program,
    process: String,
    revision: i64,
    /// The thread of Codex and its running turn.
    thread: Option<String>,
    turn: Option<String>,
    /// A turn runs: from the first prompt, or a later one, to its end.
    working: bool,
    open: Vec<Open>,
    next_request: u64,
    next_call: i64,
    /// The offer that went last, with no revision: a change makes a new revision.
    last: Option<Value>,
}

/// The lines that decline `request` for `program`, with `why`; none for a request that a decline
/// does not fit (a question).
pub(super) fn declined(program: Program, request: &Request, why: &str) -> Vec<String> {
    let deny = ProgramAnswer::Deny {
        message: why.to_owned(),
    };
    let line = match program {
        Program::ClaudeCode => ClaudeInput::answer(request, &deny),
        Program::Codex => CodexInput::answer(request, &deny),
    };
    line.into_iter().collect()
}

impl Control {
    /// The control of a session of `program` whose process is `process` (a random ID that the
    /// caller makes, CQ-021). The first prompt went with the start, so a turn runs.
    #[must_use]
    pub fn new(program: Program, process: Uuid) -> Self {
        Self {
            program,
            process: process.to_string(),
            revision: 0,
            thread: None,
            turn: None,
            working: true,
            open: Vec::new(),
            next_request: 0,
            next_call: FIRST_CALL,
            last: None,
        }
    }

    /// Takes one event of the program into the state; gives the lines that refuse a request over
    /// [`OPEN_MOST`], so that the program does not wait for an answer that cannot come.
    pub fn heard(&mut self, event: &DriveEvent) -> Vec<String> {
        match event {
            DriveEvent::Session { id, .. } if self.program == Program::Codex => {
                self.thread = Some(id.clone());
            }
            DriveEvent::TurnStarted { turn } => {
                self.working = true;
                self.turn.clone_from(turn);
            }
            DriveEvent::TurnEnded { .. } => {
                self.working = false;
                self.turn = None;
                self.open.clear();
            }
            DriveEvent::Request(request) if self.open.len() < OPEN_MOST => {
                self.next_request += 1;
                self.open.push(Open {
                    id: format!("r{}", self.next_request),
                    request: request.clone(),
                    answering: false,
                });
            }
            DriveEvent::Request(request) => {
                return declined(self.program, request, "Too many open requests");
            }
            DriveEvent::RequestClosed { id } => self.open.retain(|open| &open.request.id != id),
            _ => {}
        }
        Vec::new()
    }

    fn takes_prompt(&self) -> bool {
        !self.working
            && self.open.is_empty()
            && (self.program == Program::ClaudeCode || self.thread.is_some())
    }

    fn offered(&self) -> Vec<Offered> {
        offer::requests(
            self.open
                .iter()
                .filter(|open| !open.answering)
                .map(|open| (open.id.clone(), &open.request)),
        )
    }

    fn body(&self) -> Value {
        let mut actions = vec!["stop"];
        if self.takes_prompt() {
            actions.push("prompt");
        }
        let requests = self.offered();
        if !requests.is_empty() {
            actions.push("answer");
        }
        let mut targets = vec![json!({"kind": "end", "process": self.process})];
        if let (Program::Codex, Some(turn)) = (self.program, &self.turn) {
            targets.push(json!({"kind": "interrupt", "process": self.process, "turn": turn}));
        }
        json!({"process": self.process, "actions": actions, "stopTargets": targets,
            "requests": requests})
    }

    fn with_revision(&self, mut body: Value) -> Value {
        body["revision"] = json!(self.revision);
        body
    }

    /// The offer when it changed since the last one, with its new revision.
    pub fn changed(&mut self) -> Option<Value> {
        let body = self.body();
        if self.last.as_ref() == Some(&body) {
            return None;
        }
        self.revision += 1;
        self.last = Some(body.clone());
        Some(self.with_revision(body))
    }

    /// The last offer again, for the send each 10 seconds.
    #[must_use]
    pub fn current(&self) -> Option<Value> {
        self.last.clone().map(|body| self.with_revision(body))
    }

    /// Applies the payload of a command of a person (see the module).
    pub fn command(&mut self, payload: Value) -> Applied {
        let Ok(payload) = serde_json::from_value::<Payload>(payload) else {
            return Applied::refused(None);
        };
        match payload {
            Payload::Prompt { prompt } => self.prompt(&prompt),
            Payload::Answer {
                process,
                revision,
                request,
                answer,
            } => self.answer((&process, revision, &request), &answer),
            Payload::Stop { target } => self.stop(&target),
        }
    }

    fn call(&mut self) -> i64 {
        let id = self.next_call;
        self.next_call += 1;
        id
    }

    fn prompt(&mut self, text: &str) -> Applied {
        if text.trim().is_empty() || text.len() > PROMPT_MOST {
            return Applied::refused(None);
        }
        if !self.takes_prompt() {
            return Applied::refused(Some("busy"));
        }
        let prompt = Prompt::plain(text);
        let line = match (self.program, self.thread.clone()) {
            (Program::Codex, Some(thread)) => {
                let id = self.call();
                CodexInput::turn_start(id, &thread, &prompt, &TurnSettings::default())
            }
            _ => ClaudeInput::prompt_with(&prompt),
        };
        self.working = true;
        Applied::write(line)
    }

    fn answer(&mut self, (process, revision, id): (&str, i64, &str), answer: &Answer) -> Applied {
        if process != self.process || revision != self.revision {
            return Applied::refused(Some("target_stale"));
        }
        let program = self.program;
        let offered = self.offered().iter().any(|request| request.id() == id);
        let Some(open) = self.open.iter_mut().find(|open| open.id == id) else {
            return Applied::refused(Some("request_unknown"));
        };
        if open.answering {
            return Applied::refused(Some("request_resolved"));
        }
        // Nobody saw a request that waits for room in the offer.
        if !offered {
            return Applied::refused(Some("request_unknown"));
        }
        let Some(mapped) = answer.for_program(&open.request) else {
            return Applied::refused(Some("invalid_answer"));
        };
        let line = match program {
            Program::ClaudeCode => ClaudeInput::answer(&open.request, &mapped),
            Program::Codex => CodexInput::answer(&open.request, &mapped),
        };
        let Ok(line) = line else {
            return Applied::refused(Some("invalid_answer"));
        };
        open.answering = true;
        Applied::write(line)
    }

    fn stop(&mut self, target: &Target) -> Applied {
        match target {
            Target::End { process } if *process == self.process => Applied {
                lines: Vec::new(),
                result: Ok(()),
                end: true,
            },
            Target::Interrupt { process, turn }
                if *process == self.process && self.turn.as_deref() == Some(turn.as_str()) =>
            {
                let Some(thread) = self.thread.clone() else {
                    return Applied::refused(Some("target_stale"));
                };
                let id = self.call();
                Applied::write(CodexInput::turn_interrupt(
                    id,
                    CodexTurn {
                        thread: &thread,
                        turn,
                    },
                ))
            }
            _ => Applied::refused(Some("target_stale")),
        }
    }
}
