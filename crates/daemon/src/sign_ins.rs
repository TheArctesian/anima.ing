//! The copy of a sign-in from this computer to the hub (THR-264; K8 Section 14, task TH206).
//!
//! The person permits a program at this computer ([`switch`]); the hub cannot. The daemon
//! reports the sign-in state of each program from its status command ([`status`], BOT-022), and
//! sends the login file of a program only when the hub asks for it and the switch permits it,
//! after the checks of K8 Section 14.4 on the open descriptor ([`login_file`]). It sends it one
//! time. No log line, error or `Debug` output holds a byte of the file, its path or a `request`
//! value (LOG-007).

#[cfg(unix)]
pub mod login_file;
#[cfg(unix)]
pub mod status;
pub mod switch;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use daemon_core::wire::{
    SignInBytes, SignInCopy, SignInCopyState, SignInCopySwitch, SignInRequest,
};
use uuid::Uuid;

/// An agent program whose sign-in the hub can copy (K8 Section 14.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Program {
    ClaudeCode,
    Codex,
}

impl Program {
    pub const ALL: [Self; 2] = [Self::ClaudeCode, Self::Codex];

    /// The word of the wire and of the switch file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
        }
    }

    /// The program of `word`; `None` for a name that the daemon does not know.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|program| program.word() == word)
    }
}

/// Where the daemon runs, for what it can give (K8 Section 14.2, `unsupported`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Claude Code on macOS keeps its sign-in in the Keychain, not in a file (R-767).
    pub macos: bool,
    /// The daemon of the systemd system unit is not the user of the programs (AIS-024).
    pub system_unit: bool,
}

impl Place {
    /// Whether the daemon can read the login file of `program` here.
    #[must_use]
    pub const fn supports(self, program: Program) -> bool {
        match program {
            // Claude Code keeps its sign-in in the Keychain on macOS.
            Program::ClaudeCode => !self.system_unit && !self.macos,
            Program::Codex => !self.system_unit,
        }
    }
}

/// The `copy` of the report of `program`: unsupported before off, as the steps of K8 Section 14.4
/// are seen from the hub.
#[must_use]
pub fn copy_switch(
    program: Program,
    permitted: &BTreeSet<Program>,
    place: Place,
) -> SignInCopySwitch {
    if !place.supports(program) {
        SignInCopySwitch::Unsupported
    } else if permitted.contains(&program) {
        SignInCopySwitch::Permitted
    } else {
        SignInCopySwitch::Off
    }
}

/// The answer to `request` from `device`, by the steps of K8 Section 14.4: the switch as it is
/// now, the place, then `read` of the login file. A program that the daemon does not know is
/// `off`, as the switch cannot name it.
pub fn answer(
    (device, request): (Uuid, &SignInRequest),
    permitted: &BTreeSet<Program>,
    place: Place,
    read: impl FnOnce(Program) -> Result<SignInBytes, SignInCopyState>,
) -> SignInCopy {
    let Some(program) =
        Program::parse(&request.program).filter(|program| permitted.contains(program))
    else {
        return SignInCopy::declined(device, request, SignInCopyState::Off);
    };
    if !place.supports(program) {
        return SignInCopy::declined(device, request, SignInCopyState::Unsupported);
    }
    match read(program) {
        Ok(bytes) => SignInCopy::sent(device, request, &bytes),
        Err(state) => SignInCopy::declined(device, request, state),
    }
}
