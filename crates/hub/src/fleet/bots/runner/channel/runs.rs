//! The runs that the hub started on its runner, and the checks of a frame that names one (K12
//! Sections 4.4, 5.2 and 8.2). The hub drops a frame of a run that it did not start and counts
//! it: ten in one minute end the channel. A `refresh` passes only for the program and the revision
//! that the run holds (the one of `start`, or of its last `kept` refresh), at most once in four
//! minutes, and never after a `forgetSignIn` of that revision. The `last` refresh of a run, read at
//! its end, passes once also within the four minutes; no refresh of the run passes after it. A `forgetSignIn` that found no channel waits here for the next one (K12 Section
//! 8.3). The time is a parameter (CQ-021).

use std::collections::{HashMap, VecDeque};

use anima_runner_channel::message::{
    Program,
    from_runner::{CommandResult, Ended, Events, Offer, ReadyRun, Refresh, State},
};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::ids::AgentAccountId;

/// The frames of an unknown run in [`STRIKE_WINDOW`] that end the channel.
pub const STRIKES: usize = 10;
pub const STRIKE_WINDOW: TimeDelta = TimeDelta::minutes(1);
/// The shortest time between two refreshes of one run (K12 Section 8.2).
pub const REFRESH_EVERY: TimeDelta = TimeDelta::minutes(4);
/// The frames of one run that wait for the hub to take them (K12 Section 6.15.3: 64).
pub const FEED: usize = 64;

/// What the runner said of one run, for the code that started it (TH193, TH218).
pub enum RunReport {
    State(State),
    Events(Events),
    Offer(Offer),
    CommandResult(CommandResult),
    Ended(Ended),
    /// The runner no longer lists the run (K12 Section 4.4): it ends with the cause `lost`.
    Lost,
}

struct Known {
    program: Program,
    account: AgentAccountId,
    copy: u64,
    feed: mpsc::Sender<RunReport>,
    last_refresh: Option<DateTime<Utc>>,
    /// The run sent its `last` refresh.
    ended_refreshes: bool,
    /// The hub removed the copy that the run started with: its refreshes are refused.
    forgotten: bool,
}

/// What a `refresh` gets.
pub enum RefreshVerdict {
    /// The store decides: it seals the sign-in for the account of the run when the revision is still
    /// the current one.
    Keep(AgentAccountId),
    /// The bytes are dropped and the runner gets `refreshAck` `refused`.
    Refused,
    /// The run is not one of this runner: dropped and counted.
    Unknown,
}

/// What a `ready` asks of the hub.
pub struct Reconciled {
    /// Runs that the runner lists and the hub did not start: the hub stops them.
    pub stop: Vec<Uuid>,
    /// Runs that the hub started and the runner no longer lists: they end as `lost`.
    pub lost: Vec<mpsc::Sender<RunReport>>,
}

#[derive(Default)]
pub struct Runs {
    known: HashMap<Uuid, Known>,
    commands: HashMap<Uuid, Uuid>,
    strikes: VecDeque<DateTime<Utc>>,
    /// The `forgetSignIn` frames that found no channel, the highest revision of each account.
    forgets: Vec<(AgentAccountId, u64)>,
}

impl Runs {
    /// Records a run that the hub starts, and the feed of its reports.
    pub fn begin(
        &mut self,
        run: Uuid,
        (program, account, copy): (Program, AgentAccountId, u64),
    ) -> mpsc::Receiver<RunReport> {
        let (feed, reports) = mpsc::channel(FEED);
        let known = Known {
            program,
            account,
            copy,
            feed,
            last_refresh: None,
            ended_refreshes: false,
            forgotten: false,
        };
        self.known.insert(run, known);
        reports
    }

    /// Whether the hub started `run`.
    #[must_use]
    pub fn knows(&self, run: Uuid) -> bool {
        self.known.contains_key(&run)
    }

    /// Records a command that the hub sent to `run`.
    pub fn commanded(&mut self, command: Uuid, run: Uuid) {
        self.commands.insert(command, run);
    }

    /// The feed of `run`; at `ended` the run is forgotten.
    pub fn feed(&mut self, run: Uuid, ended: bool) -> Option<mpsc::Sender<RunReport>> {
        if ended {
            self.commands.retain(|_, of| *of != run);
            return self.known.remove(&run).map(|known| known.feed);
        }
        self.known.get(&run).map(|known| known.feed.clone())
    }

    /// The feed of the run that `command` went to; the command is then answered.
    pub fn answered(&mut self, command: Uuid) -> Option<mpsc::Sender<RunReport>> {
        let run = self.commands.remove(&command)?;
        self.feed(run, false)
    }

    /// Counts a frame of an unknown run. True when it is the tenth in one minute.
    pub fn strike(&mut self, now: DateTime<Utc>) -> bool {
        while self
            .strikes
            .front()
            .is_some_and(|first| now - *first >= STRIKE_WINDOW)
        {
            self.strikes.pop_front();
        }
        self.strikes.push_back(now);
        self.strikes.len() >= STRIKES
    }

    /// The checks of a `refresh` (K12 Section 8.2) that the channel can make without the store.
    pub fn refresh(&mut self, refresh: &Refresh, now: DateTime<Utc>) -> RefreshVerdict {
        let Some(known) = self.known.get_mut(&refresh.run) else {
            return RefreshVerdict::Unknown;
        };
        let too_soon = !refresh.last
            && known
                .last_refresh
                .is_some_and(|last| now - last < REFRESH_EVERY);
        if known.program != refresh.program
            || known.copy != refresh.copy
            || known.forgotten
            || known.ended_refreshes
            || too_soon
        {
            return RefreshVerdict::Refused;
        }
        known.last_refresh = Some(now);
        known.ended_refreshes = refresh.last;
        RefreshVerdict::Keep(known.account)
    }

    /// Records the revision that a `kept` refresh gave `run`: its next refresh names it.
    pub fn kept(&mut self, run: Uuid, copy: u64) {
        if let Some(known) = self.known.get_mut(&run) {
            known.copy = copy;
        }
    }

    /// Marks each run of `account` that holds revision `copy` or an older one, so its refreshes
    /// are refused, and keeps the `forgetSignIn` until [`Runs::take_forgets`] (K12 Section 8.3).
    pub fn forget(&mut self, account: AgentAccountId, copy: u64) {
        for known in self.known.values_mut() {
            if known.account == account && known.copy <= copy {
                known.forgotten = true;
            }
        }
        match self.forgets.iter_mut().find(|(of, _)| *of == account) {
            Some((_, highest)) => *highest = (*highest).max(copy),
            None => self.forgets.push((account, copy)),
        }
    }

    /// Each `forgetSignIn` that waits for a channel; they leave the record.
    pub fn take_forgets(&mut self) -> Vec<(AgentAccountId, u64)> {
        std::mem::take(&mut self.forgets)
    }

    /// Compares the runs of a `ready` with the runs that the hub started (K12 Section 4.4).
    pub fn reconcile(&mut self, listed: &[ReadyRun]) -> Reconciled {
        let stop = listed
            .iter()
            .map(|run| run.run)
            .filter(|run| !self.known.contains_key(run))
            .collect();
        let gone: Vec<Uuid> = self
            .known
            .keys()
            .filter(|run| !listed.iter().any(|listed| listed.run == **run))
            .copied()
            .collect();
        let lost = gone
            .into_iter()
            .filter_map(|run| self.feed(run, true))
            .collect();
        Reconciled { stop, lost }
    }
}
