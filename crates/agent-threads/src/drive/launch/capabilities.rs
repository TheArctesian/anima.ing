//! What each agent program can do in Code (THR-214): the protocol that the runner speaks with it,
//! the modes that it can hold and its controls. The runner refuses a mode that is not here.
//!
//! No control is proved by a replay yet: the recorded lines of Claude Code name no version, those
//! of Codex are made up, and there is no recorded line of Grok. So the record says at which version
//! a control was seen by hand, or that no version is known, and never that a replay proved it.

use serde::{Deserialize, Serialize};

use super::{Mode, Program};
use crate::drive::acp::{AcpAgent, COPILOT, GROK, OPENCODE};

/// The protocol of a program on its standard input and output.
#[derive(Clone, Copy, Debug)]
pub enum Protocol {
    /// The stream of JSON lines of Claude Code.
    StreamJson,
    /// `codex app-server`.
    AppServer,
    /// The Agent Client Protocol.
    Acp(&'static AcpAgent),
}

/// A control of a thread that a program can have in Code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    /// A side chat from any completed turn.
    ForkEachTurn,
    /// A prompt that joins the running turn.
    Steer,
    /// The program asks before it acts, and the person answers in the thread.
    Approvals,
    /// The program asks a question with choices.
    Questions,
    /// The steps of the plan of a turn.
    PlanSteps,
    /// An image in a prompt.
    Images,
    /// The limits of the account.
    Limits,
    /// The list of the models.
    Models,
    /// A control of a newer runner that this version has no name for: it must not make the whole
    /// answer unreadable.
    #[serde(other)]
    Unknown,
}

/// One control that a program has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub control: Control,
    /// The version of the program at which a person saw it work; `None` when no record names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<String>,
}

/// The record of one program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub modes: Vec<Mode>,
    pub controls: Vec<Held>,
}

const CLAUDE_CODE: &[(Control, Option<&str>)] = &[
    (Control::Approvals, None),
    (Control::Questions, None),
    (Control::Images, Some("2.1.311")),
    (Control::Limits, Some("2.1.341")),
    (Control::Models, None),
];

const CODEX: &[(Control, Option<&str>)] = &[
    (Control::ForkEachTurn, None),
    (Control::Steer, None),
    (Control::Approvals, None),
    (Control::Questions, None),
    (Control::PlanSteps, None),
    (Control::Images, Some("0.170")),
    (Control::Limits, None),
    (Control::Models, None),
];

const GROK_CONTROLS: &[(Control, Option<&str>)] = &[
    (Control::Approvals, None),
    (Control::PlanSteps, None),
    (Control::Images, None),
    (Control::Models, Some("1.0.92")),
];

const COPILOT_CONTROLS: &[(Control, Option<&str>)] = &[
    (Control::Approvals, Some("1.0.129")),
    (Control::Models, Some("1.0.129")),
];

const OPENCODE_CONTROLS: &[(Control, Option<&str>)] = &[
    (Control::Approvals, Some("2.7.0")),
    (Control::Models, Some("2.7.0")),
];

impl Program {
    /// Each program that the runner drives.
    pub const ALL: [Self; 5] = [
        Self::ClaudeCode,
        Self::Codex,
        Self::Grok,
        Self::Copilot,
        Self::Opencode,
    ];

    #[must_use]
    pub const fn protocol(self) -> Protocol {
        match self {
            Self::ClaudeCode => Protocol::StreamJson,
            Self::Codex => Protocol::AppServer,
            Self::Grok => Protocol::Acp(&GROK),
            Self::Copilot => Protocol::Acp(&COPILOT),
            Self::Opencode => Protocol::Acp(&OPENCODE),
        }
    }

    /// What differs in this program from the other programs that speak ACP; `None` for a program
    /// with a driver of its own.
    #[must_use]
    pub const fn acp(self) -> Option<&'static AcpAgent> {
        match self.protocol() {
            Protocol::Acp(agent) => Some(agent),
            Protocol::StreamJson | Protocol::AppServer => None,
        }
    }

    /// Whether a thread that the person starts can run in `mode`. A mode that the program cannot
    /// hold is refused, never widened (TH119).
    #[must_use]
    pub fn holds(self, mode: Mode) -> bool {
        // Each mode is named, so that a new one is not held before someone decides it.
        match (self.protocol(), mode) {
            (Protocol::Acp(agent), _) => agent.holds(mode),
            (
                Protocol::StreamJson | Protocol::AppServer,
                Mode::FullAccess | Mode::AcceptEdits | Mode::Ask,
            )
            | (Protocol::StreamJson, Mode::Plan) => true,
            // Codex 0.170 has no plan mode that a start can set (TH105).
            (Protocol::AppServer, Mode::Plan) => false,
        }
    }

    #[must_use]
    pub fn capabilities(self) -> Capabilities {
        let controls = match self {
            Self::ClaudeCode => CLAUDE_CODE,
            Self::Codex => CODEX,
            Self::Grok => GROK_CONTROLS,
            Self::Copilot => COPILOT_CONTROLS,
            Self::Opencode => OPENCODE_CONTROLS,
        };
        Capabilities {
            modes: [Mode::Ask, Mode::AcceptEdits, Mode::Plan, Mode::FullAccess]
                .into_iter()
                .filter(|mode| self.holds(*mode))
                .collect(),
            controls: controls
                .iter()
                .map(|(control, seen_at)| Held {
                    control: *control,
                    seen_at: seen_at.map(str::to_owned),
                })
                .collect(),
        }
    }
}
