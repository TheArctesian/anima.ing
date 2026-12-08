//! What an event of GitHub does for a bot (THR-265, THR-268, THR-279, OD-THR129). Pure.
//!
//! The gate compares the numeric GitHub account of the event with "Who may ask", and never a
//! login or a display name (THR-268). A failed workflow run counts as asked by the account that
//! started its attempt: GitHub's `triggering_actor` (the pusher, or the person who ran it
//! again), else its `actor` (THR-268: "a run that an event starts uses the identity of the
//! event"). So a run that a stranger makes fail through a workflow of the repository that
//! anyone can start (a comment, an issue, `pull_request_target`) starts nothing.

use chrono::TimeDelta;

use super::found::Event;
use crate::fleet::bots::model::{Bot, Place, Reason, TriggerOutcome};

/// The most events of GitHub that wait for a run, for each bot (THR-265).
pub(in crate::fleet::bots) const PENDING_MOST: i64 = 20;

/// The most refusals of a stranger (an account not on the list, or a fork) that the hub writes
/// for one bot in [`REFUSED_WINDOW`] of the times of the events (TH198, finding 3). Past it, the
/// event is used and kept by its key only: no trigger and no audit entry. So anyone who can
/// comment on a public repository cannot grow the tables of the hub without end.
pub(in crate::fleet::bots) const REFUSED_MOST: i64 = 20;
/// The window of [`REFUSED_MOST`].
pub(in crate::fleet::bots) const REFUSED_WINDOW: TimeDelta = TimeDelta::hours(1);

/// What one event does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) enum Verdict {
    /// The event starts nothing and is not kept.
    Refused(Reason),
    /// The trigger counts as skipped and is not kept: the bot is paused (THR-279), or, for a
    /// time of the schedule, a run is still active (THR-266).
    Skipped(Reason),
    /// The event is kept, and waits for a run (THR-265), for the reason that the Home shows.
    Waits(Reason),
}

impl Verdict {
    /// The outcome and the reason of the trigger that the Home shows.
    pub(in crate::fleet::bots) const fn trigger(self) -> (TriggerOutcome, Reason) {
        match self {
            Self::Refused(reason) => (TriggerOutcome::Refused, reason),
            Self::Skipped(reason) => (TriggerOutcome::Skipped, reason),
            Self::Waits(reason) => (TriggerOutcome::Waiting, reason),
        }
    }
}

/// Whether the numeric account `asker` is on "Who may ask" of `bot`. A login is never read.
pub(in crate::fleet::bots) fn may_ask(bot: &Bot, asker: Option<i64>) -> bool {
    asker.is_some_and(|asker| bot.askers.iter().any(|on| on.account == asker))
}

/// The verdict on `event` for `bot`, which holds `pending` events that wait. The identity comes
/// first, so a refusal shows also while the bot is paused.
pub(in crate::fleet::bots) fn verdict(bot: &Bot, event: &Event, pending: i64) -> Verdict {
    if event.from_fork {
        return Verdict::Refused(Reason::Fork);
    }
    if !may_ask(bot, event.asker) {
        return Verdict::Refused(Reason::NotOnList);
    }
    if bot.paused {
        return Verdict::Skipped(Reason::Paused);
    }
    if pending >= PENDING_MOST {
        return Verdict::Refused(Reason::PendingFull);
    }
    Verdict::Waits(waits_for(bot))
}

/// Whether the hub writes the trigger and the audit entry of `verdict` when the bot already has
/// `refused_lately` refusals of strangers in [`REFUSED_WINDOW`]. A refusal for a full queue is
/// always written: only an account on the list causes it, and [`PENDING_MOST`] bounds it.
pub(in crate::fleet::bots) const fn recorded(verdict: Verdict, refused_lately: i64) -> bool {
    !matches!(verdict, Verdict::Refused(Reason::NotOnList | Reason::Fork))
        || refused_lately < REFUSED_MOST
}

/// Why an event that passed the gate waits, in the words of K1: the terms, then the copy of the
/// sign-in of a bot on the hub (TH204), then the runner. No run starts before TH193, so an event
/// of a bot that is ready waits with `RUNNER_NOT_READY` (R-NEW-codev6g). The schedule uses the same
/// order (TH190).
pub(in crate::fleet::bots) const fn waits_for(bot: &Bot) -> Reason {
    if bot.terms.is_none() {
        Reason::TermsNotConfirmed
    } else if matches!(bot.definition.place, Place::Hub) && !bot.hub_sign_in {
        Reason::HubSignInMissing
    } else {
        Reason::RunnerNotReady
    }
}
