//! The sessions on the runner of the hub (TH210; Section 6.16.1 of agent-threads.md, OD-THR151 A,
//! R-780). A session starts through the start path of a run of a bot on the hub
//! ([`super::hub`]): the same gates (a runner that is READY with the program, a copy of the
//! sign-in, the warning of THR-290 and a worktree of the project), the same frame `start` with
//! the kind `session`, the same renewal of the git token and the same thread of the run (R-778).
//! Its launch and its commands are the receipts of K10 Section 6.5 with the placement `hub`.
//!
//! The hub keeps the live offer of each run in memory (K12 Section 7.3: the runner sends it again
//! each 10 seconds) and the commands that wait for their `commandResult`; both go when the run
//! ends. No prompt, sign-in or token reaches a log line, an audit entry or an error (LOG-007).

mod command;
mod follow;
mod start;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use uuid::Uuid;

use super::{Installs, Running};
use crate::fleet::agent_threads::{
    MutationPace,
    remote::{
        self, Error as LaunchError, LaunchReceipt,
        hub::{self, CommandReceipt, HubCommand, HubRefusal, HubRequest, Offer, OnHub},
    },
};

/// An offer older than this is stale (K10 Section 6.5: an offer lives 30 seconds).
const OFFER_LIVES: TimeDelta = TimeDelta::seconds(30);

/// What the hub knows of the live runs of sessions, between their reports.
#[derive(Default)]
struct Live {
    /// The last offer of each run, and when it came.
    offers: Mutex<HashMap<Uuid, (Value, DateTime<Utc>)>>,
    /// The frame ID of each command that waits for its `commandResult`: its run, its account and
    /// its command ID.
    commands: Mutex<HashMap<Uuid, (Uuid, Uuid, String)>>,
}

impl Live {
    fn offered(&self, run: Uuid, offer: Value, at: DateTime<Utc>) {
        self.offers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(run, (offer, at));
    }

    fn offer(&self, run: Uuid, now: DateTime<Utc>) -> Option<Value> {
        let offers = self.offers.lock().unwrap_or_else(PoisonError::into_inner);
        let (offer, at) = offers.get(&run)?;
        (now - *at <= OFFER_LIVES).then(|| offer.clone())
    }

    fn sent(&self, frame: Uuid, (run, account, command): (Uuid, Uuid, String)) {
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(frame, (run, account, command));
    }

    fn answered(&self, frame: Uuid) -> Option<(Uuid, String)> {
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&frame)
            .map(|(_, account, command)| (account, command))
    }

    /// Forgets the offer and the commands of a run that ended.
    fn ended(&self, run: Uuid) {
        self.offers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run);
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|_, (of, _, _)| *of != run);
    }
}

/// The runner of the hub as the sessions on the hub use it.
pub(super) struct HubSessions {
    running: Arc<Running>,
    installs: Arc<Installs>,
    live: Arc<Live>,
}

impl HubSessions {
    pub(super) fn new(running: &Arc<Running>, installs: &Arc<Installs>) -> Self {
        Self {
            running: Arc::clone(running),
            installs: Arc::clone(installs),
            live: Arc::default(),
        }
    }
}

#[async_trait]
impl OnHub for HubSessions {
    async fn start(
        &self,
        request: HubRequest,
        pace: &MutationPace,
    ) -> Result<LaunchReceipt, HubRefusal> {
        start::start(self, request, pace).await
    }

    async fn command(
        &self,
        request: HubCommand,
        pace: &MutationPace,
    ) -> Result<CommandReceipt, LaunchError> {
        command::command(self, request, pace).await
    }

    fn offer(&self, thread: Uuid) -> Option<Offer> {
        let value = self.live.offer(thread, self.running.clock.now())?;
        serde_json::from_value::<Offer>(value)
            .ok()
            .filter(Offer::valid)
    }

    async fn load(&self, program: remote::Program, account: Option<Uuid>) -> Option<u32> {
        start::load(self, (program, account)).await
    }
}

/// Ends each launch on the hub that is still open when the hub starts: no task follows its run,
/// and the runner stops it at its next `ready` (K12 Section 4.4).
pub(super) async fn end_orphans(running: &Running) {
    let ended = match running.pool.acquire().await {
        Ok(mut conn) => hub::end_orphans(&mut conn).await,
        Err(error) => Err(error),
    };
    if let Err(error) = ended {
        tracing::warn!(job = "bot_runs", %error, "the open sessions on the hub were not ended");
    }
}
