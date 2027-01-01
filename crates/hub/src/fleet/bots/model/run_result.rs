//! The result of a run of a bot and its reason (THR-296, task TH234): fixed words of the hub, never
//! a word of the runner or the node. Each reason belongs to one result, so no wrong pair exists.

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::Trigger;
use crate::ids::{BotId, DeviceId};

/// One run of a bot (THR-296). It holds no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub id: Uuid,
    pub bot: BotId,
    /// What started it; `None` when that trigger is gone.
    pub trigger: Option<Trigger>,
    /// `None` while the node has not named it.
    pub thread: Option<Uuid>,
    /// `None`: the hub.
    pub device: Option<DeviceId>,
    pub started_at: DateTime<Utc>,
    /// The time and the reason of the end; `None` while the run is active.
    pub end: Option<(DateTime<Utc>, RunReason)>,
}

/// The result of a run (THR-296). A run that is Limited or waits for the person has not ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "BotRunResult")]
pub enum RunResult {
    Succeeded,
    Failed,
    /// Somebody stopped it, and the facts show it.
    Stopped,
    /// The hub, the runner or the node was gone before the end.
    Lost,
    /// The machine did not begin the work.
    Refused,
    /// The run ended, and the hub does not hold how.
    NotKnown,
}

impl RunResult {
    /// The stored word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Lost => "lost",
            Self::Refused => "refused",
            Self::NotKnown => "not_known",
        }
    }
}

macro_rules! reasons {
    ($($(#[$doc:meta])* $variant:ident = $word:literal => $result:ident),+ $(,)?) => {
        /// Why a run ended. Each reason belongs to one result.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
        #[graphql(name = "BotRunReason")]
        pub enum RunReason { $($(#[$doc])* $variant),+ }

        impl RunReason {
            /// Each reason, for the test that compares them with the check of migration 1110.
            #[cfg(test)]
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            /// The stored word.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $word),+ }
            }

            pub(in crate::fleet::bots) fn parse(word: &str) -> Option<Self> {
                match word { $($word => Some(Self::$variant),)+ _ => None }
            }

            #[must_use]
            pub const fn result(self) -> RunResult {
                match self { $(Self::$variant => RunResult::$result),+ }
            }
        }
    };
}

reasons! {
    /// The runner said `succeeded`, or the last turn on the node completed.
    Completed = "completed" => Succeeded,

    StepFailed = "step_failed" => Failed,
    IsolationFailed = "isolation_failed" => Failed,
    SecretFailed = "secret_failed" => Failed,
    WorkspaceFailed = "workspace_failed" => Failed,
    ProgramMismatch = "program_mismatch" => Failed,
    /// It reached the longest time of a run (K12 Section 7.5).
    TimedOut = "timed_out" => Failed,
    LimitDisk = "limit_disk" => Failed,
    /// Its events waited too long for the hub (K12 Section 7.3).
    BufferFull = "buffer_full" => Failed,
    /// The copy of its sign-in left the hub during the run (K12 Section 8.3).
    SignInRemoved = "sign_in_removed" => Failed,
    /// The vendor refused the account of the run (THR-345).
    SignInRefused = "sign_in_refused" => Failed,
    /// The last turn on the node failed.
    TurnFailed = "turn_failed" => Failed,
    /// The node took the start, and its program did not start.
    StartFailed = "start_failed" => Failed,
    /// The program on the node ended with an error during its turn, and nobody asked for the end.
    ProgramFailed = "program_failed" => Failed,
    /// Something ended the program on the node during its turn, and nobody asked for the end.
    ProgramKilled = "program_killed" => Failed,
    /// The runner gave no cause for the failure, or one that this hub does not know.
    OtherFailure = "other_failure" => Failed,

    /// `stopBot`, confirmed by the runner.
    BotStopped = "bot_stopped" => Stopped,
    /// The runner names a stop by the operator.
    Operator = "operator" => Stopped,
    /// `stopAgentThread` or a person at the node ended the program there, confirmed by the node.
    ThreadEnded = "thread_ended" => Stopped,
    /// `stopBot` while the hub had no channel to the runner.
    StoppedWithoutRunner = "stopped_without_runner" => Stopped,

    /// No task of the hub follows the run: the hub restarted, or could not store the end.
    NotFollowed = "not_followed" => Lost,
    /// The runner restarted and no longer has the run, or its reports ended with no end.
    RunnerLost = "runner_lost" => Lost,
    /// The runner had no channel to the hub for too long and ended the run (K12 Section 4.4).
    Orphan = "orphan" => Lost,
    /// The container of the runner stopped during the run (K12 Section 7.5).
    Update = "update" => Lost,
    LaunchUnknown = "launch_unknown" => Lost,
    /// The device left the hub, or is no node now.
    NodeUnavailable = "node_unavailable" => Lost,

    SlotsFull = "slots_full" => Refused,
    EgressOpen = "egress_open" => Refused,
    TooSmall = "too_small" => Refused,
    RunnerRefused = "runner_refused" => Refused,
    NodeRefused = "node_refused" => Refused,
    /// The time of the start passed, or the node gave it up, before a program started.
    NotStarted = "not_started" => Refused,

    /// The last turn was interrupted, and nothing shows who did it.
    Interrupted = "interrupted" => NotKnown,
    /// The hub does not get the entries of the thread (OD-THR19).
    NotShared = "not_shared" => NotKnown,
    /// The launch ended, and the hub holds no turn of it.
    NoTurn = "no_turn" => NotKnown,
    /// The program ended before its last turn did, and nothing shows who or what ended it.
    TurnNotEnded = "turn_not_ended" => NotKnown,
    /// An older release of the hub, which keeps no record, cleared the run.
    NotRecorded = "not_recorded" => NotKnown,
    /// An outcome that this hub does not know.
    UnknownOutcome = "unknown_outcome" => NotKnown,
    /// The runner stopped the run and gave no cause that this hub knows.
    UnknownStop = "unknown_stop" => NotKnown,
}

impl RunReason {
    /// The reason in plain words, for a notification: the stored word with spaces.
    #[must_use]
    pub fn words(self) -> String {
        self.as_str().replace('_', " ")
    }
}
