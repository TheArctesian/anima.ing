//! The hub's end of the channel to its runner (K12 Sections 4 and 5; task TH215).
//!
//! The hub serves a Unix socket ([`listen`]) that only the user of the runner may use
//! (`SO_PEERCRED`), proves itself with the runner token and checks the runner's proof
//! (`anima_runner_channel::handshake`). One channel at a time: a second admitted runner ends the
//! first. [`Link`] is the one handle of the rest of the hub: `hubRunner` reads it, the removal of
//! a copied sign-in sends `forgetSignIn` through it, and TH193 starts runs through it. No run
//! starts before TH193; until then a bot on the hub waits with `RUNNER_NOT_READY`. A `refresh`
//! that passes the checks of the channel, and each `installed`, go to the one task that writes
//! them to the store ([`super::refreshes`], TH217, TH218).
//!
//! Concurrency (Section 6.15.3 of agent-threads.md): one task for the channel, a bounded queue to
//! the runner ([`QUEUE`] frames; a full queue is [`Unavailable::Full`]) and a bounded queue from
//! it, so a runner that floods waits. Each lock is synchronous and no `await` holds one. The times
//! of K12 are parameters ([`Timing`]), so the tests do not sleep.
//!
//! Logs (LOG-007): a frame is named by its type and its run only. No log, event or error holds
//! the token, a challenge, a nonce, a proof, a sign-in, a git token, a prompt or an entry.

mod checks;
#[cfg(unix)]
pub mod listen;
pub mod logins;
mod record;
mod runs;
mod session;
#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anima_runner_channel::{
    admission::Need,
    message::{
        Egress, FromHub, Program, RefreshOutcome, StopReason, Version,
        from_hub::{Ack, Command, ForgetSignIn, Install, RefreshAck, Start, Stop},
        from_runner::{Installed, Ready, Refresh},
    },
};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::mpsc;
use uuid::Uuid;

use self::{record::Record, runs::Runs};
use crate::{fleet::agent_threads::HubPlace, ids::AgentAccountId};
/// The figures of a runner, for [`Link::reported`].
pub use anima_runner_channel::message::Limits;

pub use self::{
    checks::Checking,
    record::{RunnerProgram, RunnerState, RunnerView},
    runs::RunReport,
};

/// The frames that wait to go to the runner, and from it (Section 6.15.3: 64 each way).
pub const QUEUE: usize = 64;

/// The times of the channel (K12 Sections 4.2 and 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    /// The longest proof of a new connection.
    pub handshake: Duration,
    /// The wait after a refused connection before the next accept.
    pub refused_pause: Duration,
    /// A `ping` after this long with nothing sent.
    pub ping_every: Duration,
    /// The channel ends after this long with nothing received.
    pub silent_limit: Duration,
}

impl Timing {
    /// The times of K12: 5 s to prove, 5 s after a refusal, a ping each 15 s, 45 s of silence.
    pub const K12: Self = Self {
        handshake: Duration::from_secs(5),
        refused_pause: Duration::from_secs(5),
        ping_every: Duration::from_secs(15),
        silent_limit: Duration::from_secs(45),
    };
}

/// Why a frame cannot go to the runner now. A mutation answers `UNAVAILABLE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unavailable {
    #[error("the runner has no channel")]
    NoChannel,
    #[error("the queue to the runner is full")]
    Full,
    #[error("the hub started this run already")]
    Started,
}

/// The hub asks for one install of a program at most this often (K12 Section 6: an install takes at
/// most 10 minutes).
const INSTALL_EVERY: TimeDelta = TimeDelta::minutes(10);

struct Shared {
    record: Mutex<Record>,
    runs: Mutex<Runs>,
    /// The sign-ins of the hub itself that a person has open (K12 Section 8.4).
    logins: Mutex<logins::Logins>,
    /// The accounts whose test runs now (THR-347).
    checked: Mutex<HashSet<AgentAccountId>>,
    /// When the hub last asked for the install of each program.
    installs: Mutex<HashMap<Program, DateTime<Utc>>>,
    /// The queue of the live session, if any.
    outbound: Mutex<Option<mpsc::Sender<FromHub>>>,
    /// The queue to the task that writes frames to the store, once it serves.
    to_store: Mutex<Option<mpsc::Sender<StoreFrame>>>,
    /// The sessions on the hub that start through this runner (TH210), once the runs serve them.
    hub_place: HubPlace,
}

/// A frame of the runner that the hub writes to its store, through the one task that does it
/// ([`super::refreshes::serve`]).
pub enum StoreFrame {
    /// A refreshed sign-in that passed the checks of the channel, and the account of its run (K12
    /// Section 8.2).
    Refresh(AgentAccountId, Refresh),
    /// The end of an install, for the audit entry `agent.install` (BOT-062).
    Installed(Installed),
}

/// The hub's handle of its runner. Cheap to clone; registered as schema data.
#[derive(Clone)]
pub struct Link {
    shared: Arc<Shared>,
}

impl Link {
    fn with(record: Record) -> Self {
        Self {
            shared: Arc::new(Shared {
                record: Mutex::new(record),
                runs: Mutex::default(),
                logins: Mutex::default(),
                checked: Mutex::default(),
                installs: Mutex::default(),
                outbound: Mutex::default(),
                to_store: Mutex::default(),
                hub_place: HubPlace::default(),
            }),
        }
    }

    /// A hub with no runner: `ANIMA_RUNNER_SOCKET` is empty (`NOT_INSTALLED`).
    #[must_use]
    pub fn absent() -> Self {
        Self::with(Record::new(false, Need::PLACEHOLDER))
    }

    /// A hub with a runner, which judges its size with `need` (K12 Section 9).
    #[must_use]
    pub fn new(need: Need) -> Self {
        Self::with(Record::new(true, need))
    }

    /// A hub whose runner is up and sent `ready` with `limits` and `slots`, a closed route out and
    /// an empty catalogue, but with no channel to send on: the state that the K1 reads of a test
    /// of a hub with a runner need (`hubRunner` READY, no `hubLoadWarning` for a roomy runner).
    #[must_use]
    pub fn reported(limits: Limits, slots: u32) -> Self {
        let link = Self::new(Need::PLACEHOLDER);
        let version = Version::new("0").unwrap_or_else(|| unreachable!("a fixed version"));
        let mut record = link.record();
        record.admitted(version.clone(), DateTime::UNIX_EPOCH);
        record.ready(Ready {
            protocol: anima_runner_channel::PROTOCOL,
            runner_version: version,
            catalogue: Vec::new(),
            persistent_workspaces: false,
            installed: Vec::new(),
            slots,
            limits: Some(limits),
            egress: Egress::Restricted,
            runs: Vec::new(),
        });
        drop(record);
        link
    }

    fn record(&self) -> std::sync::MutexGuard<'_, Record> {
        self.shared
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn runs(&self) -> std::sync::MutexGuard<'_, Runs> {
        self.shared
            .runs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn outbound(&self) -> std::sync::MutexGuard<'_, Option<mpsc::Sender<FromHub>>> {
        self.shared
            .outbound
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Where `startAgentSession` and the commands of a thread on the hub find the runner (TH210):
    /// the schema holds it, and the runs serve it.
    #[must_use]
    pub(crate) fn hub_place(&self) -> HubPlace {
        self.shared.hub_place.clone()
    }

    /// What `hubRunner` shows.
    #[must_use]
    pub fn view(&self) -> RunnerView {
        self.record().view()
    }

    /// Whether a bot on the hub needs `hubLoad` now (K12 Section 9, THR-290).
    #[must_use]
    pub fn load_warning(&self) -> bool {
        self.record().load_warning()
    }

    fn queue(&self, message: FromHub) -> Result<(), Unavailable> {
        let current = self.outbound();
        let outbound = current.as_ref().ok_or(Unavailable::NoChannel)?;
        if matches!(&message, FromHub::Start(start) if start.workspace.as_ref().is_some_and(|w| w.saved.is_some()))
            && !self.view().persistent_workspaces
        {
            return Err(Unavailable::NoChannel);
        }
        outbound.try_send(message).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => Unavailable::Full,
            mpsc::error::TrySendError::Closed(_) => Unavailable::NoChannel,
        })
    }

    /// Starts a run (K12 Section 5.4); the reports of the run come on the receiver. TH193 is the
    /// one caller. The sign-in and the git token in `start` are wiped when the frame is written. A
    /// `forgetSignIn` that waits for a channel goes first (K12 Section 8.3).
    ///
    /// # Errors
    /// [`Unavailable`]: no channel, a full queue, or a run that the hub started already.
    pub fn start(&self, start: Start) -> Result<mpsc::Receiver<RunReport>, Unavailable> {
        self.send_forgets()?;
        let (run, account) = (start.run, start.sign_in.account.into());
        let held = (start.program, account, start.sign_in.copy);
        let reports = {
            let mut runs = self.runs();
            if runs.knows(run) {
                return Err(Unavailable::Started);
            }
            runs.begin(run, held)
        };
        if let Err(unavailable) = self.queue(FromHub::Start(Box::new(start))) {
            self.runs().feed(run, true);
            return Err(unavailable);
        }
        Ok(reports)
    }

    /// Gives a command to a run (K12 Section 7.4); its `commandResult` comes on the feed of the run.
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn command(&self, command: Command) -> Result<(), Unavailable> {
        self.runs().commanded(command.id, command.run);
        self.queue(FromHub::Command(command))
    }

    /// Ends a run (K12 Section 7.5).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn stop(&self, run: Uuid, reason: StopReason) -> Result<(), Unavailable> {
        self.queue(FromHub::Stop(Stop { run, reason }))
    }

    /// Acknowledges the events of a run up to `sequence`, so the runner frees them from its
    /// buffer (K12 Sections 5.2 and 7.3).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn ack(&self, run: Uuid, sequence: u64) -> Result<(), Unavailable> {
        self.queue(FromHub::Ack(Ack { run, sequence }))
    }

    /// Asks the runner to install `program` (K12 Section 6).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn install(&self, request: Uuid, program: Program) -> Result<(), Unavailable> {
        self.queue(FromHub::Install(Install { request, program }))
    }

    /// As [`Link::install`], at most once in [`INSTALL_EVERY`] for each program: for the runs of the
    /// bots, the sessions on the hub and the tests of an account together.
    pub fn ask_install(&self, program: Program, now: DateTime<Utc>) {
        let mut installs = self
            .shared
            .installs
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let asked = installs.get(&program);
        if asked.is_some_and(|asked| now - *asked < INSTALL_EVERY) {
            return;
        }
        if self.install(Uuid::now_v7(), program).is_ok() {
            installs.insert(program, now);
        }
    }

    /// Ends each run of `account` that started with revision `copy` or before, after the hub
    /// removed that value (K12 Section 8.3, OD-THR157 A). From now on the hub refuses a refresh of
    /// such a run. With no channel, or a full queue, the frame waits and goes first on the next
    /// channel, before any `start`.
    pub fn forget_sign_in(&self, account: AgentAccountId, copy: u64) {
        self.runs().forget(account, copy);
        if self.send_forgets().is_err() {
            tracing::info!(job = "runner", %account, "forgetSignIn waits for the channel");
        }
    }

    /// Queues each `forgetSignIn` that waits; the ones that do not fit wait again.
    fn send_forgets(&self) -> Result<(), Unavailable> {
        let waiting = self.runs().take_forgets();
        let mut outcome = Ok(());
        for (account, copy) in waiting {
            let forget = FromHub::ForgetSignIn(ForgetSignIn {
                account: account.into(),
                copy,
            });
            if let Err(unavailable) = outcome.and_then(|()| self.queue(forget)) {
                self.runs().forget(account, copy);
                outcome = Err(unavailable);
            }
        }
        outcome
    }

    /// The `forgetSignIn` frames that wait, for the first `ready` of a channel; they leave the
    /// record.
    fn waiting_forgets(&self) -> Vec<ForgetSignIn> {
        self.runs()
            .take_forgets()
            .into_iter()
            .map(|(account, copy)| ForgetSignIn {
                account: account.into(),
                copy,
            })
            .collect()
    }

    /// Answers a `refresh` once the store decided (K12 Section 8.2, TH218). A `kept` refresh names
    /// the new revision of the copy: the run holds it from now on, and its next refresh names it.
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn refresh_ack(
        &self,
        run: Uuid,
        (outcome, copy): (RefreshOutcome, Option<u64>),
    ) -> Result<(), Unavailable> {
        if let (RefreshOutcome::Kept, Some(copy)) = (outcome, copy) {
            self.runs().kept(run, copy);
        }
        self.queue(FromHub::RefreshAck(RefreshAck { run, outcome, copy }))
    }

    /// The queue of the frames for the store, for the one task that writes them
    /// ([`super::refreshes::serve`]). A second call replaces the first queue.
    #[must_use]
    pub fn store_frames(&self) -> mpsc::Receiver<StoreFrame> {
        let (sender, receiver) = mpsc::channel(QUEUE);
        *self
            .shared
            .to_store
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(sender);
        receiver
    }

    /// Hands a frame to the task that writes it; gives it back when no task serves or its queue
    /// is full. A refresh is then answered `refused`.
    fn to_store(&self, frame: StoreFrame) -> Result<(), Box<StoreFrame>> {
        let sender = self
            .shared
            .to_store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(sender) = sender else {
            return Err(Box::new(frame));
        };
        sender.try_send(frame).map_err(|error| match error {
            mpsc::error::TrySendError::Full(frame) | mpsc::error::TrySendError::Closed(frame) => {
                Box::new(frame)
            }
        })
    }

    fn admitted(&self, version: Version, now: DateTime<Utc>) {
        self.logins().lost();
        self.record().admitted(version, now);
    }

    fn mismatched(&self, version: Version, now: DateTime<Utc>) {
        self.record().mismatched(version, now);
    }
}
