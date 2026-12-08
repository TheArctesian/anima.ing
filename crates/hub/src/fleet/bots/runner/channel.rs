//! The hub's end of the channel to its runner (K12 Sections 4 and 5; task TH215).
//!
//! The hub serves a Unix socket ([`listen`]) that only the user of the runner may use
//! (`SO_PEERCRED`), proves itself with the runner token and checks the runner's proof
//! (`anima_runner_channel::handshake`). One channel at a time: a second admitted runner ends the
//! first. [`Link`] is the one handle of the rest of the hub: `hubRunner` reads it, and TH193 starts
//! runs through it. No run starts before TH193; until then a bot on the hub waits with
//! `RUNNER_NOT_READY`.
//!
//! Concurrency (Section 6.15.3 of agent-threads.md): one task for the channel, a bounded queue to
//! the runner ([`QUEUE`] frames; a full queue is [`Unavailable::Full`]) and a bounded queue from
//! it, so a runner that floods waits. Each lock is synchronous and no `await` holds one. The times
//! of K12 are parameters ([`Timing`]), so the tests do not sleep.
//!
//! Logs (LOG-007): a frame is named by its type and its run only. No log, event or error holds
//! the token, a challenge, a nonce, a proof, a sign-in, a git token, a prompt or an entry.

#[cfg(unix)]
pub mod listen;
mod record;
mod runs;
mod session;
#[cfg(test)]
mod tests;

use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anima_runner_channel::{
    admission::Need,
    message::{
        FromHub, Program, RefreshOutcome, StopReason, Version,
        from_hub::{Command, ForgetSignIn, Install, RefreshAck, Start, Stop},
    },
};
use chrono::{DateTime, Utc};
use tokio::sync::mpsc;
use uuid::Uuid;

use self::{record::Record, runs::Runs};
pub use self::{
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

struct Shared {
    record: Mutex<Record>,
    runs: Mutex<Runs>,
    /// The queue of the live session, if any.
    outbound: Mutex<Option<mpsc::Sender<FromHub>>>,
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
                outbound: Mutex::default(),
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

    /// What `hubRunner` shows.
    #[must_use]
    pub fn view(&self) -> RunnerView {
        self.record().view()
    }

    fn queue(&self, message: FromHub) -> Result<(), Unavailable> {
        let outbound = self.outbound().clone().ok_or(Unavailable::NoChannel)?;
        outbound.try_send(message).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => Unavailable::Full,
            mpsc::error::TrySendError::Closed(_) => Unavailable::NoChannel,
        })
    }

    /// Starts a run (K12 Section 5.4); the reports of the run come on the receiver. TH193 is the
    /// one caller. The sign-in and the git token in `start` are wiped when the frame is written.
    ///
    /// # Errors
    /// [`Unavailable`]: no channel, a full queue, or a run that the hub started already.
    pub fn start(&self, start: Start) -> Result<mpsc::Receiver<RunReport>, Unavailable> {
        let (run, program, copy) = (start.run, start.program, start.sign_in.copy);
        let reports = {
            let mut runs = self.runs();
            if runs.knows(run) {
                return Err(Unavailable::Started);
            }
            runs.begin(run, (program, copy))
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

    /// Asks the runner to install `program` (K12 Section 6).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn install(&self, request: Uuid, program: Program) -> Result<(), Unavailable> {
        self.queue(FromHub::Install(Install { request, program }))
    }

    /// Ends each run of `program` that started with revision `copy` or before (K12 Section 8.3).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn forget_sign_in(&self, program: Program, copy: u64) -> Result<(), Unavailable> {
        self.queue(FromHub::ForgetSignIn(ForgetSignIn { program, copy }))
    }

    /// Answers a `refresh` once the store decided (K12 Section 8.2, TH218).
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn refresh_ack(&self, run: Uuid, outcome: RefreshOutcome) -> Result<(), Unavailable> {
        self.queue(FromHub::RefreshAck(RefreshAck { run, outcome }))
    }

    fn admitted(&self, version: Version, now: DateTime<Utc>) {
        self.record().admitted(version, now);
    }

    fn mismatched(&self, version: Version, now: DateTime<Utc>) {
        self.record().mismatched(version, now);
    }
}
