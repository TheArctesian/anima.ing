//! The sign-in state of each program (K8 Section 14.2, BOT-022): the exit code of its status
//! command, `claude auth status` or `codex login status`, with a limit of 10 seconds. The daemon
//! never opens the login file for this, and reads none of the output of the command: it may name
//! the account.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use daemon_core::wire::{SignInReport, SignInState};

use super::{Place, Program, copy_switch};
use crate::threads::runner::login;

/// The longest a status command may take (K8 Section 14.2).
pub const LIMIT: Duration = Duration::from_secs(10);

/// The words after the program.
const fn arguments(program: Program) -> [&'static str; 2] {
    match program {
        Program::ClaudeCode => ["auth", "status"],
        Program::Codex => ["login", "status"],
    }
}

const fn on_drive(program: Program) -> agent_threads::drive::Program {
    match program {
        Program::ClaudeCode => agent_threads::drive::Program::ClaudeCode,
        Program::Codex => agent_threads::drive::Program::Codex,
    }
}

/// The state that an exit code means: 0 signed in, 1 signed out; each other code, a signal and no
/// end in time are `unknown`, so a command that fails is never a sign-out.
#[must_use]
pub const fn state_of(exit: Option<i32>) -> SignInState {
    match exit {
        Some(0) => SignInState::SignedIn,
        Some(1) => SignInState::SignedOut,
        _ => SignInState::Unknown,
    }
}

/// Runs the status command at `executable` with the environment of the login `env`.
pub(crate) async fn exit_of(
    executable: &Path,
    program: Program,
    env: &[(String, String)],
) -> Option<i32> {
    let run = tokio::process::Command::new(executable)
        .args(arguments(program))
        .env_clear()
        .envs(env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status();
    tokio::time::timeout(LIMIT, run).await.ok()?.ok()?.code()
}

/// The sign-in state of `program` for the person of `env`; `unknown` when it is not installed.
pub async fn state(program: Program, env: &[(String, String)]) -> SignInState {
    let found = login::find(on_drive(program), env, login::executable, login::trusted);
    match found {
        Some(executable) => state_of(exit_of(&executable, program, env).await),
        None => SignInState::Unknown,
    }
}

/// The rows of the report: one for each program, with its state and its `copy`.
#[must_use]
pub fn rows(
    states: &[(Program, SignInState)],
    permitted: &BTreeSet<Program>,
    place: Place,
) -> Vec<SignInReport> {
    states
        .iter()
        .map(|&(program, state)| SignInReport {
            program: program.word().to_owned(),
            state,
            copy: copy_switch(program, permitted, place),
        })
        .collect()
}
