//! The runs of bots of Code (THR-263 to THR-275, THR-279; task TH193 of
//! docs/proposals/agent-threads.md; K1 by R-768, K12 by R-772).
//!
//! Each round the hub refuses each event that waited 24 hours (THR-265), settles the runs that
//! ended, and turns the oldest waiting trigger of each bot that may start into a run: on its runner
//! ([`hub`], K12 Section 5.4) or on its node through the remote start of K10 Section 6.5 ([`node`]).
//! A run on the hub gets the copy of the sign-in that the hub opens for it, a token that can push
//! to its one repository for at most one hour, renewed while the run lives (OD-THR158 A), and the
//! text of its event read again and handed in the fence of THR-269 only while nobody edited it
//! (TH198, finding 2). The reports of the run come back on the channel ([`follow`]). When the
//! trigger was an issue or a pull request, the final message of the run is posted there once as
//! its reply ([`reply`], THR-270, task TH192). The record of each run (`bots.runs`) says how it
//! ended ([`ending`], THR-296, task TH234).
//!
//! The clock is a parameter of each round, and the random bytes are a parameter of the hub
//! (CQ-021). No prompt, sign-in, token or text of GitHub reaches a log line, an audit entry or an
//! error (THR-280, LOG-007).

mod anywhere;
mod by_hand;
pub mod check;
mod choice;
mod compose;
mod ending;
mod follow;
pub mod forge;
mod given;
mod hub;
mod node;
mod reconcile;
mod reply;
mod sessions;
#[cfg(test)]
mod tests;
mod thread;

use std::{
    collections::HashSet,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use tokio::{task::JoinHandle, time::MissedTickBehavior};
use uuid::Uuid;

pub use self::anywhere::{
    Launched, PieceStarts, Queued, Spot, System, launched, piece_prompt_fits,
};
pub use self::by_hand::{ByHand, run_by_hand};
pub use self::compose::HUB_PROMPT_MOST;
pub use self::forge::{Forge, Live, Posted, PushToken, Repository, Unreached, Wanted};
pub use self::given::{LeadCause, Leads, LeadsFailed, Led};
use super::{
    Error,
    model::{Bot, Place, Program, Reason, RunReason, TriggerOutcome},
    pauses,
    runner::channel::Link,
    schedule::{Nodes, WAIT_MOST},
    store::{self, active_run, runs as stored},
    trail::{self, HUB_CLIENT},
};
use crate::{
    clock::Clock,
    engine::extensions::{self, CODE},
    fleet::{
        agent_threads::{Arrivals, MutationPace},
        credentials::Vault,
        events::{Bus, Operator, Trail, TrailEntry},
    },
    ids::{BotId, DeviceId},
};

/// How often the hub looks for a trigger that can become a run.
pub const RUNS_EVERY: Duration = Duration::from_secs(15);

/// What the runs need of the hub.
pub struct Running {
    pub pool: PgPool,
    pub bus: Bus,
    pub link: Link,
    /// The hub's one `Arrivals`: the followers of the thread of a run hear of its entries on it.
    pub arrivals: Arrivals,
    pub vault: Vault,
    pub forge: Arc<dyn Forge>,
    /// The facts of the nodes, which the wiring reads from their domains.
    pub nodes: Arc<dyn Nodes>,
    /// The workstreams that a bot leads, which the wiring reads from their domain.
    pub leads: Arc<dyn Leads>,
    pub clock: Arc<dyn Clock>,
    /// 16 random bytes from the random source of the OS, for each mark of a fence; `None` when
    /// the source fails, and then no run starts.
    pub random: fn() -> Option<[u8; 16]>,
}

/// What one round did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    pub started: usize,
    /// The events that the round refused after 24 hours.
    pub refused: usize,
    /// The runs whose end the round settled.
    pub ended: usize,
}

/// The hub's side of the runs: the shared parts, the runs on the hub that it follows, and the
/// programs that it asked the runner to install.
pub struct Starter {
    running: Arc<Running>,
    followed: Arc<Mutex<HashSet<Uuid>>>,
    pace: MutationPace,
}

impl Starter {
    /// The runs on the hub that this process follows.
    fn held_runs(&self) -> MutexGuard<'_, HashSet<Uuid>> {
        self.followed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether the account that `device` uses for `program` is Limited at `now`; `None` when its limits
/// cannot be read.
async fn limited_on(
    nodes: &dyn Nodes,
    (device, program): (DeviceId, Program),
    now: DateTime<Utc>,
) -> Option<bool> {
    match nodes.windows(device, program).await {
        Ok(windows) => Some(choice::limited(&windows, now).is_some()),
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the limits of an account were not read");
            None
        }
    }
}

impl Starter {
    #[must_use]
    /// The runs of `running`. The sessions on the hub (TH210) start through the same runner once
    /// [`Self::take_sessions`] has run.
    pub fn new(running: Running) -> Self {
        Self {
            running: Arc::new(running),
            followed: Arc::default(),
            pace: MutationPace::default(),
        }
    }

    /// Ends each session on the hub that is still open, as no task of this hub follows its run,
    /// and only then lets the link of the runner take new sessions, so that no session of this hub
    /// is taken for an orphan (security read of TH210).
    pub async fn take_sessions(&self) {
        sessions::end_orphans(&self.running).await;
        let sessions = sessions::HubSessions::new(&self.running);
        self.running.link.hub_place().serve(Arc::new(sessions));
    }

    fn follows(&self, run: Uuid) -> bool {
        self.held_runs().contains(&run)
    }

    /// A round that starts no run while Code is off (EXT-022). The runs that are active are still
    /// settled, so that each one ends as it would.
    ///
    /// # Errors
    /// As [`Self::round`], and `Switch`.
    pub async fn round_while_on(&self, now: DateTime<Utc>) -> Result<Round, Error> {
        if extensions::is_on(&self.running.pool, CODE).await? {
            self.round(now).await
        } else {
            self.settle_all(now).await
        }
    }

    /// One round at `now`.
    ///
    /// # Errors
    /// `Database`, `Unreadable` or `Audit`: the round stops, and the next round tries again.
    pub async fn round(&self, now: DateTime<Utc>) -> Result<Round, Error> {
        let mut round = self.settle_all(now).await?;
        for bot in store::list(&self.running.pool).await? {
            round.started += usize::from(self.start(&bot, now).await?);
        }
        Ok(round)
    }

    /// Refuses the events that waited too long and settles the runs that ended.
    async fn settle_all(&self, now: DateTime<Utc>) -> Result<Round, Error> {
        let pool = &self.running.pool;
        reconcile::records(pool, now).await?;
        let mut round = Round::default();
        for bot in store::list(pool).await? {
            round.refused += self.refuse_waited(&bot, now).await?;
        }
        for (id, run) in active_run::active(pool).await? {
            let Some(bot) = store::get(&mut *pool.acquire().await?, id, false).await? else {
                continue;
            };
            round.ended += usize::from(self.settle(&bot, run, now).await?);
        }
        Ok(round)
    }

    /// Starts the oldest waiting trigger of `bot` when it may start and its account is not
    /// Limited; a bot on any device starts on the machine that the hub picks (THR-291). Returns
    /// whether a run started.
    async fn start(&self, bot: &Bot, now: DateTime<Utc>) -> Result<bool, Error> {
        if !choice::may_start(bot) {
            return Ok(false);
        }
        let node = match &bot.definition.place {
            Place::AnyDevice => return anywhere::start(self, bot, now).await,
            Place::Hub => None,
            Place::Node { device, folder } => Some((*device, folder.as_str())),
        };
        if self
            .waits_for_limit(bot, node.map(|(device, _)| device), now)
            .await?
        {
            return Ok(false);
        }
        match node {
            None => hub::start(self, bot, now).await,
            Some(node) => node::start(self, bot, node, now).await,
        }
    }

    /// Whether the account of the program of `bot` on its node (`None`: the hub) is Limited now
    /// (THR-276, OD-THR135 B): its waiting triggers then say `LIMITED`, and `RUNNER_NOT_READY`
    /// again after the reset.
    async fn waits_for_limit(
        &self,
        bot: &Bot,
        node: Option<DeviceId>,
        now: DateTime<Utc>,
    ) -> Result<bool, Error> {
        let Some(limited) = self.limited(bot, node, now).await? else {
            return Ok(true);
        };
        let change = if limited {
            (Reason::RunnerNotReady, Reason::Limited)
        } else {
            (Reason::Limited, Reason::RunnerNotReady)
        };
        stored::rewait(&self.running.pool, bot.id, change).await?;
        Ok(limited)
    }

    /// Whether the account that `bot` uses on `node` is Limited at `now`. The account is the one of
    /// the node, or, on the hub (`None`), of the node that the account of the bot was copied from; no node reports
    /// the limits of a sign-in that the hub made itself, so it is never Limited here. `None`
    /// when the facts cannot be read: the trigger waits for the next round.
    async fn limited(
        &self,
        bot: &Bot,
        node: Option<DeviceId>,
        now: DateTime<Utc>,
    ) -> Result<Option<bool>, Error> {
        let program = bot.definition.program;
        let device = if node.is_some() {
            node
        } else {
            let account = (program, bot.definition.account);
            store::sign_ins::usable(&self.running.pool, account)
                .await?
                .and_then(|(_, device)| device)
        };
        let Some(device) = device else {
            return Ok(Some(false));
        };
        Ok(limited_on(self.running.nodes.as_ref(), (device, program), now).await)
    }

    /// Settles the run of `bot` when it ended: a run on the hub that no task follows (the hub
    /// restarted; the runner stops it at its next `ready`, K12 Section 4.4), or a launch on a node
    /// whose receipt says that it ended. The machine is the one of the run, which for a bot on any
    /// device is the one that the hub picked. Returns whether the round released it.
    async fn settle(&self, bot: &Bot, run: Uuid, now: DateTime<Utc>) -> Result<bool, Error> {
        match bot.active_device {
            Some(device) => node::settle(self, bot, (run, device), now).await,
            None if !self.follows(run) => {
                end(&self.running, (bot.id, run), RunReason::NotFollowed, now).await
            }
            None => Ok(false),
        }
    }

    /// Refuses each event of `bot` that waited 24 hours (THR-265), with its audit entry.
    async fn refuse_waited(&self, listed: &Bot, now: DateTime<Utc>) -> Result<usize, Error> {
        let mut tx = self.running.pool.begin().await?;
        let Some(bot) = store::get(&mut tx, listed.id, true).await? else {
            return Ok(0);
        };
        let references = stored::refuse_waited_events(&mut tx, bot.id, now - WAIT_MOST).await?;
        let refused = (TriggerOutcome::Refused, Reason::WaitedTooLong);
        for (kind, reference) in &references {
            let entry = trail::decided(&bot, (*kind, reference), refused);
            audit(&self.running, &mut tx, entry, now).await?;
        }
        tx.commit().await?;
        Ok(references.len())
    }
}

/// Ends the active run `run` of a bot with `reason` in a transaction of its own ([`pauses::end_run`]).
/// Returns whether this call ended it.
async fn end(
    running: &Running,
    run: (BotId, Uuid),
    reason: RunReason,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let mut tx = running.pool.begin().await?;
    let released = pauses::end_run(&mut tx, &running.bus, (run, reason), now).await?;
    tx.commit().await?;
    Ok(released)
}

/// Writes one audit entry of the hub in the transaction of its change.
async fn audit(
    running: &Running,
    conn: &mut sqlx::PgConnection,
    entry: TrailEntry,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    Trail::new(&running.bus, (Operator::hub(), HUB_CLIENT), now)
        .write(conn, entry)
        .await
        .map_err(Error::Audit)
}

/// Starts the runs: a round each `every`, the first at once. A round that fails is logged by its
/// fixed words, and the next round tries again.
#[must_use]
pub fn start_runs(starter: Starter, every: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        starter.take_sessions().await;
        let mut ticks = tokio::time::interval(every);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            let now = starter.running.clock.now();
            if let Err(error) = starter.round_while_on(now).await {
                tracing::warn!(job = "bot_runs", %error, "the runs of the bots were not started");
            }
        }
    })
}
