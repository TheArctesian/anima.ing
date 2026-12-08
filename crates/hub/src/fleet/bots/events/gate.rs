//! What an event of GitHub does for a bot (THR-265, THR-268, THR-279, OD-THR129). Pure.
//!
//! The gate compares the numeric GitHub account of the event with "Who may ask", and never a
//! login or a display name (THR-268). A failed workflow run counts as asked by the account that
//! started its attempt: GitHub's `triggering_actor` (the pusher, or the person who ran it
//! again), else its `actor` (THR-268: "a run that an event starts uses the identity of the
//! event"). So a run that a stranger makes fail through a workflow of the repository that
//! anyone can start (a comment, an issue, `pull_request_target`) starts nothing.

use super::found::Event;
use crate::fleet::bots::model::{Bot, Place, Reason, TriggerOutcome};

/// The most events of GitHub that wait for a run, for each bot (THR-265).
pub(in crate::fleet::bots) const PENDING_MOST: i64 = 20;

/// What one event does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) enum Verdict {
    /// The event starts nothing and is not kept.
    Refused(Reason),
    /// The bot is paused: the event counts as skipped and is not kept (THR-279).
    Skipped,
    /// The event is kept, and waits for a run (THR-265). The reason is the one that K1 has for
    /// the wait; `None` when K1 has none: the runner of a run on a node is not built (TH193).
    Waits(Option<Reason>),
}

impl Verdict {
    /// The outcome and the reason of the trigger that the Home shows; `None` when no trigger
    /// can be written, because K1 needs a reason for each outcome but `STARTED`.
    pub(in crate::fleet::bots) const fn trigger(self) -> Option<(TriggerOutcome, Reason)> {
        match self {
            Self::Refused(reason) => Some((TriggerOutcome::Refused, reason)),
            Self::Skipped => Some((TriggerOutcome::Skipped, Reason::Paused)),
            Self::Waits(Some(reason)) => Some((TriggerOutcome::Waiting, reason)),
            Self::Waits(None) => None,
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
        return Verdict::Skipped;
    }
    if pending >= PENDING_MOST {
        return Verdict::Refused(Reason::PendingFull);
    }
    Verdict::Waits(waits_for(bot))
}

/// Why an event that passed the gate waits, in the words of K1. No run starts in TH191: the
/// runner is TH193, and the sign-in of the hub is TH204, so the hub holds no copy of one.
const fn waits_for(bot: &Bot) -> Option<Reason> {
    if bot.terms.is_none() {
        Some(Reason::TermsNotConfirmed)
    } else if matches!(bot.definition.place, Place::Hub) {
        Some(Reason::HubSignInMissing)
    } else {
        None
    }
}
