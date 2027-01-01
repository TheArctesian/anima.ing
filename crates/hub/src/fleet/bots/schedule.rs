//! The schedule of bots of Code (THR-264 to THR-266, THR-279; task TH190 of
//! docs/proposals/agent-threads.md; K1 by R-768).
//!
//! Each 30 seconds the hub reads each bot with a schedule. When a time of it came, the hub writes
//! one trigger of the kind SCHEDULE for the last time that came, however many it missed (THR-266; each
//! other one is MISSED, and one notification tells the missed times of a day, THR-298):
//! SKIPPED while the bot is paused (counted for `resumeBot`, THR-279) or while a run is active;
//! REFUSED with `PENDING_FULL` while a time already waits, or with the switch of the node that is off
//! (OD-THR133); else WAITING, for the confirmation of the terms, the copy of the sign-in on the hub,
//! the node that is down, or the runner (`RUNNER_NOT_READY`). A time that waited 24 hours is REFUSED
//! with `WAITED_TOO_LONG` (THR-265). No run starts: the runner and its start are TH193.
//!
//! The clock is a parameter of each round (CQ-021). No instructions, prompt or text of GitHub
//! reach a log line, an audit entry or an error (THR-280, LOG-007).

pub(in crate::fleet::bots) mod gate;
pub mod node;
#[cfg(test)]
mod tests;
pub mod times;
mod timing;

use std::{sync::Arc, time::Duration};

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;
use tokio::{task::JoinHandle, time::MissedTickBehavior};

pub use self::node::{Node, NodeUnreadable, Nodes, Start, Window};
use super::{
    Error,
    model::{Bot, Place},
    store::{self, pauses::MissedDay},
};
use crate::{
    clock::Clock,
    engine::extensions::{self, CODE},
    fleet::{
        events::Bus,
        notifications::{self, BotNotice},
    },
};

/// How often the hub reads the schedules: a time is handled at most this late.
pub const SCHEDULE_EVERY: Duration = Duration::from_secs(30);

/// A time that waits this long is refused (THR-265, ROU-007).
pub const WAIT_MOST: TimeDelta = TimeDelta::hours(24);

/// The count of the next times that K1 shows in `Bot.upcoming` (THR-277).
pub const UPCOMING: usize = 5;

/// What the schedule needs of the hub.
pub struct Ticking {
    pub pool: PgPool,
    pub bus: Bus,
    /// The facts of the nodes, which the wiring reads from their domains.
    pub nodes: Arc<dyn Nodes>,
    /// When this hub started: a daemon needs some time to report to it again.
    pub started: DateTime<Utc>,
}

/// What one round did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// The times that wrote a trigger.
    pub times: usize,
    /// The times that start no run because the hub did not handle them in time (THR-298).
    pub missed: usize,
    /// The waiting times that the round refused after 24 hours.
    pub refused: usize,
    /// The bots whose node could not be read: their time stays due for the next round.
    pub unread: usize,
}

impl std::ops::AddAssign for Tick {
    fn add_assign(&mut self, other: Self) {
        self.times += other.times;
        self.missed += other.missed;
        self.refused += other.refused;
        self.unread += other.unread;
    }
}

/// Starts the schedule: a round each `every`, the first at once, at the time of `clock`. A round
/// that fails is logged by its fixed words, and the next round tries again.
#[must_use]
pub fn tick_schedules(ticking: Ticking, clock: Arc<dyn Clock>, every: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(every);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            if let Err(error) = ticking.round_while_on(clock.now()).await {
                tracing::warn!(job = "bot_schedule", %error, "the schedules of the bots were not read");
            }
        }
    })
}

/// The next times of the schedule of `bot` after `now`, at most [`UPCOMING`]: `Bot.upcoming`, and
/// its first is `Bot.nextAt`. None with no schedule, or while the bot is paused.
#[must_use]
pub fn planned(bot: &Bot, now: DateTime<Utc>) -> Vec<DateTime<Utc>> {
    match &bot.definition.schedule {
        Some(schedule) if !bot.paused => times::upcoming(schedule, now, UPCOMING),
        _ => Vec::new(),
    }
}

impl Ticking {
    /// A round, or nothing while Code is off (EXT-022). The times that come meanwhile are handled when
    /// it is on again, as those of a hub that was down.
    ///
    /// # Errors
    /// As [`Self::round`], and `Switch`.
    pub async fn round_while_on(&self, now: DateTime<Utc>) -> Result<Tick, Error> {
        if extensions::is_on(&self.pool, CODE).await? {
            self.round(now).await
        } else {
            Ok(Tick::default())
        }
    }

    /// Handles the schedule of each bot at `now`. A bot whose node cannot be read is counted and
    /// left for the next round.
    ///
    /// # Errors
    /// `Database`, `Unreadable` or `Audit`: the round stops; the bots after it are handled by the
    /// next round.
    pub async fn round(&self, now: DateTime<Utc>) -> Result<Tick, Error> {
        let mut tick = Tick::default();
        for bot in store::list(&self.pool).await? {
            let node = match self.node_of(&bot).await {
                Ok(node) => node,
                Err(error) => {
                    tracing::warn!(job = "bot_schedule", %error, "the node of a bot was not read");
                    tick.unread += 1;
                    continue;
                }
            };
            tick += timing::time(self, (&bot, node), now).await?;
        }
        self.tell_missed(now).await?;
        Ok(tick)
    }

    /// Queues one notification for each day with times that the hub did not handle in time (THR-298). A
    /// day that was told is not told again, also after a restart of the hub.
    async fn tell_missed(&self, now: DateTime<Utc>) -> Result<(), Error> {
        let mut tx = self.pool.begin().await?;
        for MissedDay { day, times, bots } in store::pauses::take_missed_days(&mut tx, now).await? {
            let notice = BotNotice::Missed { day, times, bots };
            notifications::queue_bot_notice(&mut tx, (&notice, now))
                .await
                .map_err(Error::Notice)?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The facts of the node of `bot`: `None` on the hub, and for a bot on any device.
    async fn node_of(&self, bot: &Bot) -> Result<Option<Node>, NodeUnreadable> {
        let definition = &bot.definition;
        let Place::Node { device, folder } = &definition.place else {
            return Ok(None);
        };
        let start = Start {
            project: definition.project,
            folder,
            program: definition.program,
        };
        self.nodes.node(*device, start).await.map(Some)
    }
}
