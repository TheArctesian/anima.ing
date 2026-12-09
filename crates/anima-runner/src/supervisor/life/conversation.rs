//! The first turn of a run (K12 Section 7.1 step 6; THR-275): the lines that go to the program, and
//! when the turn ends, through the drive of `crates/agent-threads`. Pure. A bot run has one prompt
//! and no person: the conversation answers no request of the program (THR-275, THR-031); a
//! request stays open until the run is stopped or reaches its longest time. A session goes on
//! after the turn with the commands of a person ([`super::control`]).
//!
//! Claude Code: `initialize`, then the prompt. Codex: `initialize`; on its answer `initialized`
//! and `thread/start` in the workspace; when Codex names the thread, `turn/start` with the
//! prompt. A line that the drive does not know and that could wait for an answer ends the turn
//! (THR-046: fail closed).

use std::path::PathBuf;

use agent_threads::drive::{
    ClaudeInput, CodexInput, CodexPlace, DriveEvent, Mode, ProgramRequestId, Prompt, TurnOutcome,
    TurnSettings,
};
use anima_runner_channel::message::Program;

/// The ID of the `initialize` of Claude Code.
const CLAUDE_INITIALIZE: &str = "anima-initialize";
const CODEX_INITIALIZE: i64 = 1;
const CODEX_THREAD: i64 = 2;
const CODEX_TURN: i64 = 3;

/// How the turn of a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// The program said that the turn ended.
    Turn(TurnOutcome),
    /// The program refused a step of the start, or said a line that could wait for an answer
    /// that the drive does not know.
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    Claude,
    /// Codex: `initialize` waits for its answer.
    CodexStarting,
    /// Codex: `thread/start` went; the thread has no name yet.
    CodexThread,
    /// Codex: `turn/start` went.
    CodexTurn,
}

/// The turn of one run.
#[derive(Debug)]
pub struct Conversation {
    stage: Stage,
    workspace: PathBuf,
    /// The mode of THR-033 of the thread of Codex: Full access for a run of a bot.
    mode: Mode,
}

impl Conversation {
    /// The conversation of `program` in `workspace`, and its first lines.
    #[must_use]
    pub fn open(program: Program, workspace: PathBuf, prompt: &Prompt) -> (Self, Vec<String>) {
        match program {
            Program::ClaudeCode => (
                Self {
                    stage: Stage::Claude,
                    workspace,
                    mode: Mode::FullAccess,
                },
                vec![
                    ClaudeInput::initialize(CLAUDE_INITIALIZE),
                    ClaudeInput::prompt_with(prompt),
                ],
            ),
            Program::Codex => (
                Self {
                    stage: Stage::CodexStarting,
                    workspace,
                    mode: Mode::FullAccess,
                },
                vec![CodexInput::initialize(CODEX_INITIALIZE)],
            ),
        }
    }

    /// The same conversation with its thread of Codex in `mode` (a session, R-NEW-hubsessions).
    #[must_use]
    pub const fn in_mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    /// The lines that answer `event`, and the end of the turn when it came.
    pub fn heard(&mut self, event: &DriveEvent, prompt: &Prompt) -> (Vec<String>, Option<Finish>) {
        match event {
            DriveEvent::TurnEnded { outcome, .. } => (Vec::new(), Some(Finish::Turn(*outcome))),
            DriveEvent::Unknown {
                stops_turn: true, ..
            } => (Vec::new(), Some(Finish::Refused)),
            DriveEvent::Reply { id, ok, .. } => self.replied(id, *ok),
            DriveEvent::Session { id, .. } if self.stage == Stage::CodexThread => {
                self.stage = Stage::CodexTurn;
                let line = CodexInput::turn_start(CODEX_TURN, id, prompt, &TurnSettings::default());
                (vec![line], None)
            }
            _ => (Vec::new(), None),
        }
    }

    fn replied(&mut self, id: &ProgramRequestId, ok: bool) -> (Vec<String>, Option<Finish>) {
        let ours = match (&self.stage, id) {
            (Stage::CodexStarting, ProgramRequestId::Number(CODEX_INITIALIZE))
            | (Stage::CodexThread, ProgramRequestId::Number(CODEX_THREAD))
            | (Stage::CodexTurn, ProgramRequestId::Number(CODEX_TURN)) => true,
            (Stage::Claude, ProgramRequestId::Text(text)) => text == CLAUDE_INITIALIZE,
            _ => false,
        };
        if !ours {
            return (Vec::new(), None);
        }
        if !ok {
            return (Vec::new(), Some(Finish::Refused));
        }
        if self.stage != Stage::CodexStarting {
            return (Vec::new(), None);
        }
        self.stage = Stage::CodexThread;
        let place = CodexPlace {
            folder: &self.workspace,
            kept: None,
            mcp: None,
        };
        let lines = vec![
            CodexInput::initialized(),
            CodexInput::thread_start(CODEX_THREAD, place, self.mode, None),
        ];
        (lines, None)
    }
}
