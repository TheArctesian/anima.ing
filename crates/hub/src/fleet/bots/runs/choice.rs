//! When a waiting trigger becomes a run (THR-264, THR-265, THR-272; K12 Sections 5.4 and 6). Pure:
//! the facts and the time are parameters (CQ-021).

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use super::super::events::{found, waits_for};
use super::super::model::{Bot, Program, Reason};
use super::super::runner::{
    channel::{RunnerState, RunnerView},
    from_channel,
};
use super::super::schedule::{Node, Window};
use super::forge::Posted;
use crate::fleet::agent_threads::LastTurn;

/// The hub sends a new git token this long before GitHub ends the old one (K12 Section 5.4).
pub const RENEW_BEFORE: TimeDelta = TimeDelta::minutes(10);
/// A renewal that failed is tried again after this time.
pub const RENEW_RETRY: Duration = Duration::from_secs(60);

/// Whether `bot` may start a run now, by its own record: not paused, no active run, and nothing
/// but the runner to wait for (the terms are confirmed; a bot on the hub has the copy of its
/// sign-in).
#[must_use]
pub fn may_start(bot: &Bot) -> bool {
    !bot.paused && bot.active_run.is_none() && waits_for(bot) == Reason::RunnerNotReady
}

/// The account of the program is Limited (THR-191, THR-276): no run starts until `until`, the
/// last reset of a window that it reached; `None` when the program gave no time of a reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limited {
    pub until: Option<DateTime<Utc>>,
}

/// Whether the account with `windows` is Limited at `now` (OD-THR135 B: only when Limited, with
/// no reserve). A window whose reset has passed limits nothing, as its report is older than the
/// reset.
#[must_use]
pub fn limited(windows: &[Window], now: DateTime<Utc>) -> Option<Limited> {
    let reached: Vec<&Window> = windows
        .iter()
        .filter(|window| window.reached && window.resets_at.is_none_or(|at| at > now))
        .collect();
    if reached.is_empty() {
        return None;
    }
    let until = if reached.iter().all(|window| window.resets_at.is_some()) {
        reached.iter().filter_map(|window| window.resets_at).max()
    } else {
        None
    };
    Some(Limited { until })
}

/// What the runner of the hub lacks for a run of `bot`, or `None` when it can take one now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// The runner is not `READY`, or each slot is busy: the trigger waits.
    Runner,
    /// The program is not installed: the hub asks for the install, and the trigger waits.
    Program,
}

/// What the runner lacks for `bot`, from the view that `hubRunner` shows.
#[must_use]
pub fn hub_lacks(bot: &Bot, runner: &RunnerView) -> Option<Lack> {
    runner_lacks(bot.definition.program, runner)
}

/// What the runner lacks for a run of `program` (a bot, or a session on the hub, TH210).
#[must_use]
pub fn runner_lacks(program: Program, runner: &RunnerView) -> Option<Lack> {
    if runner.state != RunnerState::Ready || runner.active_runs >= runner.slots {
        return Some(Lack::Runner);
    }
    let installed = runner
        .programs
        .iter()
        .any(|offered| from_channel(offered.program) == program && offered.installed);
    (!installed).then_some(Lack::Program)
}

/// Whether the node of a bot takes a start now: its daemon reports and both switches are on.
#[must_use]
pub fn node_takes(node: Node) -> bool {
    node.up && node.switched_off().is_none()
}

/// Whether the copy of the issue or comment that the hub read again holds the text that the gate saw: nobody
/// edited it (TH198, finding 2).
#[must_use]
pub fn unedited(posted: &Posted) -> bool {
    found::unedited(posted.created_at, posted.updated_at)
}

/// How long until the hub sends a new git token for a token that GitHub ends at `expires_at`.
#[must_use]
pub fn renew_in(expires_at: DateTime<Utc>, now: DateTime<Utc>) -> Duration {
    (expires_at - RENEW_BEFORE - now)
        .to_std()
        .unwrap_or(Duration::ZERO)
}

/// Whether a launch on a node has ended, by the state and the binding of its receipt (K10
/// Section 6.5): a start that the node refused or that failed, a thread that ended, or a launch
/// that the hub retired.
#[must_use]
pub fn ended_on_node(state: &str, binding: &str) -> bool {
    matches!(
        state,
        "refused" | "failed" | "stopped" | "expired" | "retired"
    ) || binding == "unavailable"
}

/// Whether the work of a run on a node is over, by the last turn of its thread: its program ended,
/// or its last turn ended and it is idle, so no request to the person is open, and no child works
/// (THR-265). A thread that waits for its first prompt is idle too, and its run is not over.
#[must_use]
pub fn over(turn: &LastTurn) -> bool {
    match turn.state.as_str() {
        "stopped" => true,
        "idle" => turn.outcome.is_some() && !turn.work_after && !turn.child_works,
        _ => false,
    }
}

/// Whether the last turn of a run on a node succeeded, so that its final message is its reply
/// (THR-270).
#[must_use]
pub fn succeeded(turn: &LastTurn) -> bool {
    turn.outcome.as_deref() == Some("completed") && !turn.work_after
}
