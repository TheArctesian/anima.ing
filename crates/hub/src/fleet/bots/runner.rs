//! The runner of the hub: what a bot that runs on the hub needs before its run (THR-264,
//! THR-290; task TH204). The run itself, its worktree and its workers are TH193.
//!
//! The runner is the one reader of the copied sign-ins ([`sign_in`]): it opens the copy of the
//! program and writes it into the home folder of the run, readable by the hub user only, where
//! the program reads its own login file. No other module can see the plain bytes.

pub mod channel;
#[cfg(unix)]
pub mod home;
#[cfg(unix)]
pub mod install;
pub mod load;
mod sign_in;
#[cfg(test)]
mod tests;

pub use sign_in::{LARGEST, Refused, SignIn};

use super::model::Program;

/// Where the program keeps its login file, below the home folder of its run. Claude Code on Linux
/// keeps `~/.claude/.credentials.json` (on macOS it uses the Keychain, so a copy from a Mac is not
/// verified, R-NEW-codev6e); Codex keeps `~/.codex/auth.json`.
#[must_use]
pub const fn login_file(program: Program) -> &'static str {
    match program {
        Program::ClaudeCode => ".claude/.credentials.json",
        Program::Codex => ".codex/auth.json",
    }
}
