//! The events of GitHub that start bots of Code (THR-267 to THR-269; task TH191; OD-THR129 by
//! R-765, OD-THR130 by R-766).
//!
//! Each 60 seconds the hub reads, through its GitHub App and the live reads of K-E1 Section 13,
//! the repository of each bot that listens to an event: the new comments and the new issues and
//! pull requests (a mention of `@anima-<name>`, or the opening itself, THR-294), the added labels
//! (`anima-<name>`) and the failed workflow runs. The comments and the issues are read from a
//! cursor; the labels, the runs and the sides of the pull requests are the newest page. Each event is used one time for each bot, by its GitHub ID
//! (`bots.events`). The gate compares the numeric account only ([`gate`]). An event that passes
//! waits for a run: the runner is TH193.
//!
//! No text of GitHub, login or e-mail address reaches a log line, an audit entry, an event or an
//! error (THR-280, LOG-007). A run gets the text later, in the fence of [`fenced`] (THR-269).

mod fence;
pub(in crate::fleet::bots) mod found;
mod gate;
mod mention;
pub(in crate::fleet::bots) mod read;
mod taking;
#[cfg(test)]
mod tests;
mod waking;

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use tokio::{task::JoinHandle, time::MissedTickBehavior};

pub use self::fence::{Handed, Header, Mark, TEXT_MOST, fenced, handed, header_line};
pub use self::waking::wake;
pub(in crate::fleet::bots) use self::{
    found::Event,
    gate::{Verdict, may_ask, waits_for},
};
use super::{Error, model::Bot, store};
use crate::{
    engine::{
        extensions::{self, CODE},
        sources::Scheduling,
    },
    ids::RepositoryId,
    work::projects,
};

/// How often the hub reads the events of the bots (OD-THR130, R-766).
pub const EVENTS_EVERY: Duration = Duration::from_secs(60);
/// How long the hub keeps a refused trigger: the default period of the event log (K2).
pub const REFUSED_KEPT: TimeDelta = TimeDelta::days(90);

/// What the reader needs of the hub: the parts of a live read of GitHub, with the clock.
pub struct Watching {
    pub scheduling: Scheduling,
}

/// What one round did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The repositories that the round read.
    pub repositories: usize,
    /// The events that a bot used for the first time.
    pub used: usize,
    /// Of them, the refusals of strangers past the cap, kept by their key only (TH198).
    pub unrecorded: usize,
}

/// Starts the reader: a round each `every`, the first at once. A round that fails is logged by
/// its fixed words and the next round tries again.
#[must_use]
pub fn watch_events(watching: Watching, every: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(every);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            match watching.round_while_on().await {
                Ok(round) if round.unrecorded > 0 => tracing::info!(
                    job = "bot_events",
                    unrecorded = round.unrecorded,
                    "refusals of strangers past the cap were used and not recorded"
                ),
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(job = "bot_events", %error, "the events of the bots were not read");
                }
            }
        }
    })
}

/// The bots that listen to an event, by their repository, in the order of the list.
fn by_repository(bots: Vec<Bot>) -> Vec<(RepositoryId, Vec<Bot>)> {
    let mut groups: Vec<(RepositoryId, Vec<Bot>)> = Vec::new();
    for bot in bots
        .into_iter()
        .filter(|bot| !bot.definition.events.is_empty())
    {
        let repository = bot.definition.repository;
        match groups.iter_mut().find(|(id, _)| *id == repository) {
            Some((_, group)) => group.push(bot),
            None => groups.push((repository, vec![bot])),
        }
    }
    groups
}

impl Watching {
    /// A round, or nothing while Code is off (EXT-022): the hub then asks GitHub nothing for a bot.
    ///
    /// # Errors
    /// As [`Self::round`], and `Switch`.
    pub async fn round_while_on(&self) -> Result<Round, Error> {
        if extensions::is_on(&self.scheduling.pool, CODE).await? {
            self.round().await
        } else {
            Ok(Round::default())
        }
    }

    /// Reads each repository of a bot that listens to an event once, and uses each new event
    /// for each of its bots. A repository that cannot be read now is left for the next round.
    ///
    /// # Errors
    /// `Database`, `Unreadable` or `Audit`: the round stops, and the cursors of the repository
    /// that failed stay, so the next round reads its events again.
    pub async fn round(&self) -> Result<Round, Error> {
        let s = &self.scheduling;
        let mut round = Round::default();
        for (repository, bots) in by_repository(store::list(&s.pool).await?) {
            let Some(readable) = projects::readable(&s.pool, repository).await else {
                continue;
            };
            round.repositories += 1;
            let (activity, moves) = read::activity(s, (repository, &readable), &bots).await?;
            for bot in &bots {
                let (used, unrecorded) = used(s, (bot, repository), &activity).await?;
                round.used += used;
                round.unrecorded += unrecorded;
            }
            for moved in moves {
                store::events::set_cursor(&s.pool, repository, moved.list, moved.since).await?;
            }
        }
        Ok(round)
    }
}

/// Takes each event of `activity` that `bot` listens to, and counts the events used for the
/// first time and, of them, those kept by their key only.
async fn used(
    s: &Scheduling,
    (bot, repository): (&Bot, RepositoryId),
    activity: &found::Activity,
) -> Result<(usize, usize), Error> {
    let (mut used, mut unrecorded) = (0, 0);
    for event in found::events_for(bot, activity) {
        match taking::take(s, (bot.id, repository), &event).await? {
            Some(taking::Used::Unrecorded) => (used, unrecorded) = (used + 1, unrecorded + 1),
            Some(taking::Used::Recorded(_)) => used += 1,
            None => {}
        }
    }
    Ok((used, unrecorded))
}

/// Forgets what the hub no longer needs of the events (TH198, finding 3): the key of each used
/// event that waits for no run and is older than [`found::HORIZON`] and one day more (an older
/// event starts nothing, and the day covers a round that runs during the prune), and each refused
/// trigger older than [`REFUSED_KEPT`]. Returns the rows deleted.
///
/// # Errors
/// `Database`.
pub async fn forget(db: &sqlx::PgPool, now: DateTime<Utc>) -> Result<u64, Error> {
    let keys = now - found::HORIZON - TimeDelta::days(1);
    store::events::forget(db, keys, now - REFUSED_KEPT).await
}
