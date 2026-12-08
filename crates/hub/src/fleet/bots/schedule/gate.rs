//! What a time of the schedule does for a bot (THR-264 to THR-266, THR-279; OD-THR133). Pure.
//!
//! The order: a pause skips (THR-279); an active run skips (THR-266); a pending time refuses the
//! next one (THR-265: "the schedule keeps at most one pending trigger"); a switch of the node that
//! is off refuses (THR-264); else the time waits, for the reasons of the events in their order
//! (`TERMS_NOT_CONFIRMED`, `HUB_SIGN_IN_MISSING`, then the runner), with `NODE_DOWN` before the runner for
//! a node whose daemon does not report. No run starts before TH193, so a ready bot waits with
//! `RUNNER_NOT_READY` (R-NEW-codev6g).

use super::node::Node;
use crate::fleet::bots::{
    events::{Verdict, waits_for},
    model::{Bot, Reason},
};

/// The verdict on one time of `bot`. `node` holds the facts of its node, `None` for the hub;
/// `pending` says whether a time of the schedule already waits.
#[must_use]
pub(in crate::fleet::bots) fn verdict(bot: &Bot, node: Option<Node>, pending: bool) -> Verdict {
    if bot.paused {
        return Verdict::Skipped(Reason::Paused);
    }
    if bot.active_run.is_some() {
        return Verdict::Skipped(Reason::ActiveRun);
    }
    if pending {
        return Verdict::Refused(Reason::PendingFull);
    }
    if let Some(reason) = node.and_then(Node::switched_off) {
        return Verdict::Refused(reason);
    }
    match waits_for(bot) {
        Reason::RunnerNotReady if node.is_some_and(|node| !node.up) => {
            Verdict::Waits(Reason::NodeDown)
        }
        reason => Verdict::Waits(reason),
    }
}
