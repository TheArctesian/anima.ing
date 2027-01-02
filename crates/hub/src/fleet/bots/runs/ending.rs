//! How a run of a bot ended (THR-296, task TH234), as the fixed reason that gives its result. Pure: the facts of the end are the parameter. The words of the runner and of the node are only
//! compared with the fixed words here and never kept, so no text reaches the record (LOG-007).

use super::{super::model::RunReason, choice};
use crate::fleet::agent_threads::LastTurn;

/// What the hub knows when a run ends.
#[derive(Clone, Copy, Debug)]
pub enum Facts<'a> {
    /// The runner refused the start, with its cause (K12 Section 5.4).
    RunnerRefused(Option<&'a str>),
    /// The runner reported `ended` (K12 Section 7.6).
    RunnerEnded {
        outcome: &'a str,
        cause: Option<&'a str>,
    },
    /// The launch on a node ended or its last turn did: the state and the cause of its receipt
    /// (K10 Section 6.5), and the last turn when the hub holds its thread.
    NodeEnded {
        state: &'a str,
        cause: Option<&'a str>,
        turn: Option<&'a LastTurn>,
    },
}

/// The reason of the end that `facts` show.
#[must_use]
pub fn reason(facts: Facts<'_>) -> RunReason {
    match facts {
        Facts::RunnerRefused(cause) => refused_by_runner(cause),
        Facts::RunnerEnded { outcome, cause } => ended_by_runner(outcome, cause),
        Facts::NodeEnded { state, cause, turn } => {
            let ended_by_command = cause == Some("thread_ended") || asked_at_the_node(turn);
            turn.and_then(|turn| last_turn(turn, ended_by_command))
                .or_else(|| turn.and_then(|turn| ended_program(turn, ended_by_command)))
                .unwrap_or_else(|| ended_launch(state, cause, turn.is_some()))
        }
    }
}

fn refused_by_runner(cause: Option<&str>) -> RunReason {
    match cause {
        Some("slots_full") => RunReason::SlotsFull,
        Some("egress_open") => RunReason::EgressOpen,
        Some("too_small") => RunReason::TooSmall,
        _ => RunReason::RunnerRefused,
    }
}

/// An outcome that is new is not known: `failed` would count against the bot for a word that may
/// mean something else. A cause that is new keeps the outcome that came with it.
fn ended_by_runner(outcome: &str, cause: Option<&str>) -> RunReason {
    match outcome {
        "succeeded" => RunReason::Completed,
        "refused" => refused_by_runner(cause),
        "failed" => cut_short(cause).unwrap_or(RunReason::OtherFailure),
        "stopped" => match cause {
            Some("bot_stopped") => RunReason::BotStopped,
            Some("operator") => RunReason::Operator,
            _ => cut_short(cause).unwrap_or(RunReason::UnknownStop),
        },
        _ => RunReason::UnknownOutcome,
    }
}

/// The causes that mean the same with the outcomes `failed` and `stopped` (K10 Section 7, K12
/// Sections 7.5 and 7.6). None of them shows that a person stopped the run.
fn cut_short(cause: Option<&str>) -> Option<RunReason> {
    Some(match cause? {
        "step_failed" => RunReason::StepFailed,
        "isolation_failed" => RunReason::IsolationFailed,
        "secret_failed" => RunReason::SecretFailed,
        "workspace_failed" => RunReason::WorkspaceFailed,
        "program_mismatch" => RunReason::ProgramMismatch,
        "timed_out" | "limit_seconds" => RunReason::TimedOut,
        "limit_disk" => RunReason::LimitDisk,
        "buffer_full" => RunReason::BufferFull,
        "sign_in_removed" => RunReason::SignInRemoved,
        "sign_in_refused" => RunReason::SignInRefused,
        "orphan" => RunReason::Orphan,
        "update" => RunReason::Update,
        "lost" => RunReason::RunnerLost,
        "expired" => RunReason::NotFollowed,
        _ => return None,
    })
}

/// What the last turn shows; `None` when it did not end.
fn last_turn(turn: &LastTurn, ended_by_command: bool) -> Option<RunReason> {
    if choice::succeeded(turn) {
        return Some(RunReason::Completed);
    }
    let outcome = turn.outcome.as_deref().filter(|_| !turn.work_after)?;
    Some(match outcome {
        "failed" => RunReason::TurnFailed,
        "interrupted" if ended_by_command => RunReason::ThreadEnded,
        "interrupted" => RunReason::Interrupted,
        _ => RunReason::UnknownOutcome,
    })
}

/// Whether the node says that somebody asked for the end of the program.
fn asked_at_the_node(turn: Option<&LastTurn>) -> bool {
    turn.is_some_and(|turn| turn.end.as_deref() == Some("asked"))
}

/// What the end of the program shows when its last turn did not end (K9 Section 4.2). A command to end
/// it comes first, however the program then ended. A program that ended with no error, and one of an
/// older daemon, which names no end, show nothing.
fn ended_program(turn: &LastTurn, ended_by_command: bool) -> Option<RunReason> {
    match turn.end.as_deref()? {
        _ if ended_by_command => Some(RunReason::ThreadEnded),
        "error" => Some(RunReason::ProgramFailed),
        "killed" => Some(RunReason::ProgramKilled),
        _ => None,
    }
}

/// What the receipt shows when no last turn does. A retired receipt keeps its cause.
fn ended_launch(state: &str, cause: Option<&str>, has_thread: bool) -> RunReason {
    match (state, cause) {
        ("refused", _)
        | (_, Some("refused" | "target_unavailable" | "WORK_OFF" | "LAUNCH_CONFLICT")) => {
            RunReason::NodeRefused
        }
        ("failed", _) | (_, Some("failed")) => RunReason::StartFailed,
        ("stopped" | "expired" | "queued", _) | (_, Some("stopped" | "expired")) => {
            RunReason::NotStarted
        }
        (_, Some("thread_ended")) => RunReason::ThreadEnded,
        (_, Some("sharing_withdrawn" | "publication_timeout")) => RunReason::NotShared,
        (_, Some("device_unavailable")) => RunReason::NodeUnavailable,
        _ if has_thread => RunReason::TurnNotEnded,
        _ => RunReason::NoTurn,
    }
}
