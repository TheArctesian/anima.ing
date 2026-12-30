//! The gateway side of the Guacamole handshake (K4 Section 3, GW-010), as guacd answers it.
//!
//! As guacd does, the gateway sends `ready` before it reaches the device (GW-015).
//! No error and no `Debug` output holds a value from `connect` (LOG-007).

mod opening;
mod prompt;
mod rdp;

use guac_protocol::Instruction;

use crate::frames::Formats;
pub use opening::{Desktop, Opening, Secret};
pub use prompt::{Credential, Prompt, PromptStep};
pub use rdp::{Certificate, Rdp, Security};

const VNC: &str = "vnc";
const RDP: &str = "rdp";
/// The protocol version the gateway speaks; the hub answers with the same (K4 Section 3).
const VERSION: &str = "VERSION_1_5_0";
/// The `connect` values read for both protocols, in `args` order; RDP adds `rdp::ARGUMENTS`.
const ARGUMENTS: [&str; 7] = [
    "hostname",
    "port",
    "username",
    "password",
    "disable-copy",
    "disable-paste",
    "quality-preset",
];
/// The `connect` values read for VNC after [`ARGUMENTS`].
const VNC_ARGUMENTS: [&str; 3] = ["cert-fingerprints", "read-only", "pass-through"];
/// The only text an `error` carries, as guacd's (K4 Section 4).
const ERROR_TEXT: &str = "Aborted. See logs.";

/// Why the gateway refuses a handshake. The hub gets `error` with [`Refused::status`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("the first instruction was not select")]
    NotSelect,
    #[error("the selected protocol is not served")]
    NotServed,
    #[error("an instruction came that the handshake does not have at this point")]
    Unexpected,
    #[error("connect came before a size")]
    NoSize,
    #[error("the value of {argument} cannot be used")]
    BadValue { argument: &'static str },
    #[error("the device's security setting is one the gateway does not have")]
    SecurityNotServed,
}

impl Refused {
    /// The Guacamole status: unsupported for a protocol not served, else bad request (`protocol-types.h`).
    #[must_use]
    pub const fn status(self) -> u16 {
        match self {
            Self::NotServed | Self::SecurityNotServed => 0x0100,
            _ => 0x0300,
        }
    }
}

/// `error` with the fixed text and `status`: what ends a handshake or a session.
#[must_use]
pub fn error(status: u16) -> Instruction {
    Instruction::new("error", [ERROR_TEXT.to_owned(), status.to_string()])
}

/// `ready` with the connection's ID, which the hub keeps and never shows (GW-014).
#[must_use]
pub fn ready(connection_id: &str) -> Instruction {
    Instruction::new("ready", [connection_id])
}

/// What the caller does after an instruction from the hub.
#[derive(Debug)]
pub enum Step {
    /// Send this, then go on reading.
    Send(Instruction),
    Read,
    /// The hub sent `connect`: send [`ready`], then open this session.
    Opened(Box<Opening>),
}

enum State {
    AwaitingSelect,
    Collecting {
        rdp: bool,
        size: Option<(usize, usize)>,
        formats: Formats,
    },
    Finished,
}

pub struct Handshake {
    state: State,
}

impl Default for Handshake {
    fn default() -> Self {
        Self {
            state: State::AwaitingSelect,
        }
    }
}

impl Handshake {
    /// Advances the handshake with one instruction from the hub.
    ///
    /// # Errors
    /// [`Refused`]: send [`error`] with its status and close. Every later instruction is
    /// refused too.
    pub fn on_instruction(&mut self, instruction: Instruction) -> Result<Step, Refused> {
        let state = std::mem::replace(&mut self.state, State::Finished);
        let (next, step) = advance(state, instruction)?;
        self.state = next;
        Ok(step)
    }
}

fn advance(state: State, instruction: Instruction) -> Result<(State, Step), Refused> {
    let State::Collecting { rdp, size, formats } = state else {
        return match (state, instruction.opcode.as_str()) {
            (State::AwaitingSelect, "select") => select(&instruction),
            (State::AwaitingSelect, _) => Err(Refused::NotSelect),
            _ => Err(Refused::Unexpected),
        };
    };
    let collecting = |size, formats| State::Collecting { rdp, size, formats };
    match instruction.opcode.as_str() {
        "size" => {
            let size = opening::size(&instruction.args)?;
            Ok((collecting(Some(size), formats), Step::Read))
        }
        "image" => {
            let jpeg = instruction
                .args
                .iter()
                .any(|mimetype| mimetype == "image/jpeg");
            let formats = Formats { jpeg, ..formats };
            Ok((collecting(size, formats), Step::Read))
        }
        "video" => {
            let video = instruction
                .args
                .iter()
                .any(|mimetype| mimetype == crate::frames::VIDEO);
            let formats = Formats { video, ..formats };
            Ok((collecting(size, formats), Step::Read))
        }
        "audio" | "timezone" | "name" | "nop" => Ok((collecting(size, formats), Step::Read)),
        "connect" => {
            let size = size.ok_or(Refused::NoSize)?;
            let opening = Opening::from_connect(instruction.args, rdp, size, formats)?;
            Ok((State::Finished, Step::Opened(Box::new(opening))))
        }
        _ => Err(Refused::Unexpected),
    }
}

fn select(instruction: &Instruction) -> Result<(State, Step), Refused> {
    let rdp = match instruction.args.first().map(String::as_str) {
        Some(VNC) => false,
        Some(RDP) => true,
        _ => return Err(Refused::NotServed),
    };
    let more: &[&str] = if rdp { &rdp::ARGUMENTS } else { &VNC_ARGUMENTS };
    let names = [VERSION]
        .into_iter()
        .chain(ARGUMENTS)
        .chain(more.iter().copied());
    let state = State::Collecting {
        rdp,
        size: None,
        formats: Formats::default(),
    };
    Ok((state, Step::Send(Instruction::new("args", names))))
}
