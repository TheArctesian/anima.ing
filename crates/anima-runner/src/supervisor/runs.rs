//! The record of the runs of the supervisor (K12 Sections 5.4, 7.1, 7.5 and 8): who holds which
//! slot, in which state, how to stop it, and whether its refreshed sign-in still goes to the hub.
//! Pure, behind a synchronous lock that no `await` holds.

use std::{collections::HashMap, time::Duration};

use anima_runner_channel::{
    admission::{self, Admission, Need},
    message::{
        Code, Egress, Limits, Program, RefreshOutcome, RunKind, RunState,
        from_hub::{Git, Start},
        from_runner::ReadyRun,
    },
};
use tokio::{
    sync::{mpsc, oneshot},
    time::Instant,
};
use uuid::Uuid;

use crate::slots::{Slot, Slots};

/// What the runner found of its surroundings at the last survey.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    pub egress: Egress,
    pub limits: Option<Limits>,
}

/// The longest wait for the answer to a refresh; after it the run may send the next one.
pub const ANSWER_WAIT: Duration = Duration::from_secs(30);

/// The new git tokens that wait for their run: the hub sends one each 50 minutes, or each minute
/// while GitHub gives none, so two are more than a run ever holds.
pub const RENEWALS: usize = 2;

/// The commands of a person that wait for their session (K12 Section 7.4): the hub admits at
/// most 32 open commands of a thread, and the drive takes each one at once.
pub const COMMANDS: usize = 8;

/// A command of a person to a session: the ID of its frame and its payload of K10 Section 6.5 D,
/// which the drive parses (never trusts) and answers with `commandResult`.
#[derive(Debug)]
pub struct Commanded {
    pub id: Uuid,
    pub payload: serde_json::Value,
}

struct Entry {
    program: Program,
    /// The account of the hub whose sign-in the run holds.
    account: Uuid,
    /// The revision that the run holds: the one of `start`, or of its last `kept` refresh.
    copy: u64,
    state: RunState,
    stop: Option<oneshot::Sender<Code>>,
    /// The hub still takes a refresh of this run: no `forgetSignIn` of its revision, no `stale`
    /// and no `refused` came (K12 Section 8.2).
    refreshes: bool,
    /// When the run sent the refresh that waits for its answer.
    asked: Option<Instant>,
    /// The new git tokens for the life of the run (K12 Section 7.4).
    renewals: mpsc::Sender<Git>,
    /// The commands of a person; `None` for a run of a bot, which takes none (THR-275).
    commands: Option<mpsc::Sender<Commanded>>,
    /// The last sequence of `events` that the run sent, and the last that the hub acknowledged
    /// (K12 Section 7.3).
    sent: u64,
    acked: u64,
}

/// The answer to a `start`.
#[derive(Debug)]
pub enum Taken {
    /// A second `start` of a run that the runner holds: its current state.
    Known(RunState),
    /// The runner takes no run now, with the cause.
    Refused(Code),
    /// The run holds `slot`; `stopped` gives the cause of an early end, `renewals` its new git
    /// tokens and `commands` the commands of a person to a session.
    Started {
        slot: Slot,
        stopped: oneshot::Receiver<Code>,
        renewals: mpsc::Receiver<Git>,
        commands: Option<mpsc::Receiver<Commanded>>,
    },
}

fn code(word: &str) -> Code {
    Code::new(word).unwrap_or_else(|| unreachable!("{word} is a fixed code"))
}

pub struct Runs {
    slots: Slots,
    entries: HashMap<Uuid, Entry>,
    need: Need,
}

impl Runs {
    #[must_use]
    pub fn new(slots: u32, need: Need) -> Self {
        Self {
            slots: Slots::new(slots),
            entries: HashMap::new(),
            need,
        }
    }

    /// Takes a slot for `start`, unless the run is known, the egress is open, the slice is too
    /// small or each slot is busy.
    pub fn take(&mut self, start: &Start, surroundings: Surroundings) -> Taken {
        self.admit(start, surroundings, false)
    }

    pub(super) fn admit(
        &mut self,
        start: &Start,
        surroundings: Surroundings,
        draining: bool,
    ) -> Taken {
        if let Some(entry) = self.entries.get(&start.run) {
            return Taken::Known(entry.state);
        }
        if draining {
            return Taken::Refused(code("slots_full"));
        }
        let open = self.slots.open();
        match admission::judge(
            surroundings.egress,
            surroundings.limits.as_ref(),
            open,
            self.need,
        ) {
            Admission::EgressOpen => return Taken::Refused(code("egress_open")),
            Admission::TooSmall => return Taken::Refused(code("too_small")),
            Admission::Takes => {}
        }
        let Ok(slot) = self.slots.take(start.run) else {
            return Taken::Refused(code("slots_full"));
        };
        let (stop, stopped) = oneshot::channel();
        let (renewals, renewed) = mpsc::channel(RENEWALS);
        let (commands, commanded) = if start.kind == RunKind::Session {
            let (commands, commanded) = mpsc::channel(COMMANDS);
            (Some(commands), Some(commanded))
        } else {
            (None, None)
        };
        let entry = Entry {
            program: start.program,
            account: start.sign_in.account,
            copy: start.sign_in.copy,
            state: RunState::Preparing,
            stop: Some(stop),
            refreshes: true,
            asked: None,
            renewals,
            commands,
            sent: 0,
            acked: 0,
        };
        self.entries.insert(start.run, entry);
        Taken::Started {
            slot,
            stopped,
            renewals: renewed,
            commands: commanded,
        }
    }

    pub fn set_state(&mut self, run: Uuid, state: RunState) {
        if let Some(entry) = self.entries.get_mut(&run) {
            entry.state = state;
        }
    }

    /// Asks `run` to end with `cause`; false for a run that is not held or already asked.
    pub fn stop(&mut self, run: Uuid, cause: Code) -> bool {
        let stop = self
            .entries
            .get_mut(&run)
            .and_then(|entry| entry.stop.take());
        stop.is_some_and(|stop| stop.send(cause).is_ok())
    }

    /// Hands a new git token to `run` (K12 Section 7.4), or gives the cause of the refusal:
    /// `thread_unknown`, `thread_ended`, or `busy` when two tokens already wait.
    ///
    /// # Errors
    /// The cause of the refusal, a code of K10 Section 6.5.
    pub fn renew(&self, run: Uuid, git: Git) -> Result<(), &'static str> {
        let entry = self.entries.get(&run).ok_or("thread_unknown")?;
        entry
            .renewals
            .try_send(git)
            .map_err(|refused| match refused {
                mpsc::error::TrySendError::Full(_) => "busy",
                mpsc::error::TrySendError::Closed(_) => "thread_ended",
            })
    }

    /// Hands a command of a person to the session `run`, whose drive answers it, or gives the
    /// cause of the refusal: `thread_unknown`, `no_process` for a run of a bot (THR-275),
    /// `thread_ended`, or `busy` when [`COMMANDS`] already wait.
    ///
    /// # Errors
    /// The cause of the refusal, a code of K10 Section 6.5 or of this text.
    pub fn command(&self, run: Uuid, command: Commanded) -> Result<(), &'static str> {
        let entry = self.entries.get(&run).ok_or("thread_unknown")?;
        let commands = entry.commands.as_ref().ok_or("no_process")?;
        commands.try_send(command).map_err(|refused| match refused {
            mpsc::error::TrySendError::Full(_) => "busy",
            mpsc::error::TrySendError::Closed(_) => "thread_ended",
        })
    }

    /// Records that `run` sent its events up to `sequence`.
    pub fn sent(&mut self, run: Uuid, sequence: u64) {
        if let Some(entry) = self.entries.get_mut(&run) {
            entry.sent = entry.sent.max(sequence);
        }
    }

    /// Records the `ack` of the hub: each event of `run` up to `sequence` is held there. An `ack`
    /// of a sequence that the run did not send, or of an older one, changes nothing.
    pub fn ack(&mut self, run: Uuid, sequence: u64) {
        if let Some(entry) = self.entries.get_mut(&run)
            && sequence <= entry.sent
        {
            entry.acked = entry.acked.max(sequence);
        }
    }

    /// The last sequence of `run` that the hub acknowledged.
    #[must_use]
    pub fn acked(&self, run: Uuid) -> u64 {
        self.entries.get(&run).map_or(0, |entry| entry.acked)
    }

    /// Stops each run of `program` that holds revision `copy` or an older one
    /// (`forgetSignIn`, OD-THR157), and gives them.
    pub fn forget(&mut self, account: Uuid, copy: u64) -> Vec<Uuid> {
        let runs: Vec<Uuid> = self
            .entries
            .iter_mut()
            .filter(|(_, entry)| entry.account == account && entry.copy <= copy)
            .map(|(run, entry)| {
                entry.refreshes = false;
                *run
            })
            .collect();
        runs.into_iter()
            .filter(|run| self.stop(*run, code("sign_in_removed")))
            .collect()
    }

    /// Whether a changed login file of `run` still goes to the hub.
    #[must_use]
    pub fn refreshes(&self, run: Uuid) -> bool {
        self.entries.get(&run).is_some_and(|entry| entry.refreshes)
    }

    /// Whether the refresh that `run` sent at most [`ANSWER_WAIT`] before `now` waits for its
    /// answer; never after a `forgetSignIn` of its revision.
    #[must_use]
    pub fn awaits_answer(&self, run: Uuid, now: Instant) -> bool {
        self.entries
            .get(&run)
            .filter(|entry| entry.refreshes)
            .and_then(|entry| entry.asked)
            .is_some_and(|asked| now.saturating_duration_since(asked) < ANSWER_WAIT)
    }

    /// The revision that the next refresh of `run` names, which is then asked at `now`; `None`
    /// when the hub takes no more refreshes of the run or has not answered the last one.
    pub fn ask_refresh(&mut self, run: Uuid, now: Instant) -> Option<u64> {
        if !self.refreshes(run) || self.awaits_answer(run, now) {
            return None;
        }
        let entry = self.entries.get_mut(&run)?;
        entry.asked = Some(now);
        Some(entry.copy)
    }

    /// Records the answer of the hub to a refresh of `run` (K12 Section 8.2): after `kept` the run
    /// holds the new revision `copy`; after `stale` or `refused` it sends no more.
    pub fn answered(&mut self, run: Uuid, outcome: RefreshOutcome, copy: Option<u64>) {
        let Some(entry) = self.entries.get_mut(&run) else {
            return;
        };
        entry.asked = None;
        match (outcome, copy) {
            (RefreshOutcome::Kept, Some(copy)) => entry.copy = copy,
            _ => entry.refreshes = false,
        }
    }

    /// Ends `run`: its slot is free when the clean-up passed its checks, else closed.
    pub fn finish(&mut self, run: Uuid, slot: Slot, clean: bool) {
        self.entries.remove(&run);
        if clean {
            self.slots.free(slot);
        } else {
            self.slots.close(slot);
        }
    }

    /// The runs that `ready` lists.
    #[must_use]
    pub fn listed(&self) -> Vec<ReadyRun> {
        self.entries
            .iter()
            .map(|(run, entry)| ReadyRun {
                run: *run,
                state: entry.state,
                last_sequence: entry.sent,
            })
            .collect()
    }

    /// The slots that `ready` names: each one that is not closed.
    #[must_use]
    pub fn open_slots(&self) -> u32 {
        self.slots.open()
    }

    /// Each run that the runner holds.
    #[must_use]
    pub fn all(&self) -> Vec<Uuid> {
        self.entries.keys().copied().collect()
    }
}
