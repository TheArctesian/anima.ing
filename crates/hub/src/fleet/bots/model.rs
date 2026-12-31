//! The record of a bot of Code and of its triggers (THR-261 to THR-268, THR-279, THR-284).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod run_result;

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub use self::run_result::{Run, RunReason, RunResult};
use crate::ids::{AgentAccountId, BotId, BotTriggerId, DeviceId, ProjectId, RepositoryId};

/// At this count of active workers in one run, and above it, the client shows the caution of
/// THR-272 (R-766). It never stops a run.
pub const WORKER_CAUTION: i32 = 16;

/// The agent program of a bot (K1 `AgentThreadLaunchProgram`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    ClaudeCode,
    Codex,
}

impl Program {
    pub(super) const ALL: [Self; 2] = [Self::ClaudeCode, Self::Codex];

    /// The stored word, which is also the K10 word of a start offer.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
        }
    }

    /// The name in a sentence.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "claude_code" => Some(Self::ClaudeCode),
            "codex" => Some(Self::Codex),
            _ => None,
        }
    }
}

/// Where a run goes (THR-264): the hub, the default, a node and a folder that it offered, or any
/// device, where the hub picks the machine of each run (THR-291).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Hub,
    Node { device: DeviceId, folder: String },
    AnyDevice,
}

impl Place {
    /// The device, the folder and "any device", as their columns.
    pub(super) fn parts(&self) -> (Option<DeviceId>, Option<&str>, bool) {
        match self {
            Self::Hub => (None, None, false),
            Self::Node { device, folder } => (Some(*device), Some(folder.as_str()), false),
            Self::AnyDevice => (None, None, true),
        }
    }

    /// Whether a run may go to the runner of the hub: on the hub, and on any device (THR-290).
    #[must_use]
    pub const fn may_use_hub(&self) -> bool {
        matches!(self, Self::Hub | Self::AnyDevice)
    }
}

macro_rules! words {
    ($(#[$doc:meta])* $name:ident as $graphql:literal { $($variant:ident = $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Enum)]
        #[graphql(name = $graphql)]
        pub enum $name { $($variant),+ }

        impl $name {
            /// The stored word.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $word),+ }
            }

            pub(super) fn parse(word: &str) -> Option<Self> {
                match word { $($word => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

words!(
    /// A day of a time of day (THR-266).
    Weekday as "BotWeekday" {
        Monday = "monday", Tuesday = "tuesday", Wednesday = "wednesday", Thursday = "thursday",
        Friday = "friday", Saturday = "saturday", Sunday = "sunday",
    }
);

words!(
    /// The events of GitHub that start a run (OD-THR129, R-765; THR-294).
    EventKind as "BotEventKind" {
        Mention = "mention", Label = "label", FailedWorkflowRun = "failed_workflow_run",
        IssueOpened = "issue_opened", PullRequestOpened = "pull_request_opened",
    }
);

words!(
    /// What started a trigger.
    TriggerKind as "BotTriggerKind" {
        Schedule = "schedule", Mention = "mention", Label = "label",
        FailedWorkflowRun = "failed_workflow_run", IssueOpened = "issue_opened",
        PullRequestOpened = "pull_request_opened", Manual = "manual", Workstream = "workstream",
    }
);

impl TriggerKind {
    /// Whether a trigger of this kind with this outcome names its author in K1
    /// (`BotTrigger.author`): a mention, a label, an opened issue or pull request (THR-294), and a
    /// refused failed workflow run, which names the account that caused the run (R-769). A
    /// schedule, a run by hand and a failed run that was not refused have none.
    #[must_use]
    pub const fn names_author(self, outcome: TriggerOutcome) -> bool {
        match self {
            Self::Mention | Self::Label | Self::IssueOpened | Self::PullRequestOpened => true,
            Self::FailedWorkflowRun => matches!(outcome, TriggerOutcome::Refused),
            Self::Schedule | Self::Manual | Self::Workstream => false,
        }
    }
}

words!(
    /// What a trigger did: a wait, a skip or a refusal is not an error (THR-265, THR-266).
    TriggerOutcome as "BotTriggerOutcome" {
        Started = "started", Waiting = "waiting", Skipped = "skipped", Refused = "refused",
        Missed = "missed",
    }
);

words!(
    /// Why a bot waits or is broken, and why a trigger waited, was skipped or was refused. Fixed
    /// words; never text of a run or of GitHub.
    Reason as "BotReason" {
        NoMachine = "no_machine", TermsNotConfirmed = "terms_not_confirmed", NodeDown = "node_down", Limited = "limited",
        Cap = "cap", ActiveRun = "active_run", Paused = "paused", NotOnList = "not_on_list",
        Fork = "fork", PendingFull = "pending_full", WaitedTooLong = "waited_too_long",
        ProgramMissing = "program_missing", NotSignedIn = "not_signed_in",
        NodeTermsNotConfirmed = "node_terms_not_confirmed", WorkOff = "work_off",
        ThreadsOff = "threads_off", HubSignInMissing = "hub_sign_in_missing",
        InstallFailed = "install_failed", RepositoryGone = "repository_gone",
        RunnerNotReady = "runner_not_ready", Edited = "edited",
        NotHandled = "not_handled", NothingChanged = "nothing_changed",
        LeadNeedsComputer = "lead_needs_computer", ComputerOutdated = "computer_outdated",
    }
);

words!(
    /// Why the hub paused a bot (THR-297, THR-338). A pause of the person has no cause.
    PauseCause as "BotPauseCause" {
        Failures = "failures", ComputerOff = "computer_off",
    }
);

/// A pause that the hub made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HubPause {
    pub cause: PauseCause,
    /// Why the last run failed or was lost, for [`PauseCause::Failures`].
    pub last: Option<RunReason>,
    pub at: DateTime<Utc>,
}

/// The state of a bot (THR-284).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "BotState")]
pub enum State {
    Active,
    Paused,
    Waiting,
    Broken,
}

/// When a schedule fires (THR-266): a time of day on days of the week, or an interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    /// `time` is `HH:MM`, 24 hours; `days` holds each day once, in week order.
    At { time: String, days: Vec<Weekday> },
    /// 1 to 168 hours.
    Every { hours: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub when: When,
    /// An IANA name, for example `Europe/Berlin`.
    pub time_zone: String,
}

/// The whole definition of a bot, checked: what `makeBot` and `changeBot` take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    pub program: Program,
    pub local_model: Option<String>,
    pub project: ProjectId,
    pub repository: RepositoryId,
    pub place: Place,
    /// The account of the hub that the bot names (THR-342); `None` for the default of the program.
    pub account: Option<AgentAccountId>,
    /// Not a secret (THR-263), and in no audit entry, log or error (THR-280).
    pub instructions: String,
    pub schedule: Option<Schedule>,
    /// Each kind once, in a fixed order.
    pub events: Vec<EventKind>,
    pub workers: i32,
}

/// One account of "Who may ask" (THR-268). The gate compares `account` only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asker {
    pub account: i64,
    /// The last login that the hub saw: data, never compared (MCP-008).
    pub login: Option<String>,
}

/// The confirmation of THR-273, bound to the revision that it confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    pub at: DateTime<Utc>,
    pub revision: i32,
    pub program: Program,
    pub place: Place,
}

/// A bot as the hub keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bot {
    pub id: BotId,
    pub definition: Definition,
    pub askers: Vec<Asker>,
    pub paused: bool,
    /// `None` while the bot is not paused, and for a pause of the person.
    pub hub_pause: Option<HubPause>,
    pub skipped_while_paused: i32,
    /// The thread of the active run, which the runner sets (TH193).
    pub active_run: Option<Uuid>,
    /// The node of the active run; `None` for a run on the hub and with no active run. A bot on
    /// any device runs where the hub picked (THR-291).
    pub active_device: Option<DeviceId>,
    pub terms: Option<Terms>,
    /// Whether a run on the hub can use the account of the bot: the hub holds its sign-in, and it does
    /// not need a new one (THR-264, THR-345). Only a bot on the hub needs it.
    pub hub_sign_in: bool,
    pub revision: i32,
    pub created_at: DateTime<Utc>,
    pub changed_at: DateTime<Utc>,
}

impl Bot {
    /// The mention in a comment of GitHub: `@anima-<name>` (THR-263).
    #[must_use]
    pub fn handle(&self) -> String {
        format!("@anima-{}", self.definition.name)
    }

    /// Whether each run is on the hub: its place, or any device with an account that the hub holds
    /// (THR-342).
    #[must_use]
    pub const fn on_hub_only(&self) -> bool {
        match self.definition.place {
            Place::Hub => true,
            Place::AnyDevice => self.definition.account.is_some(),
            Place::Node { .. } => false,
        }
    }

    /// The state and its reason (THR-284), from the record alone. A pause comes first; then a
    /// bot on the hub with no copy of the sign-in of its program is Broken (THR-264: "the bot is
    /// Broken until the person names a node again"); then a bot waits for the confirmation of its
    /// terms. The facts of a node (BOT-022, THR-264) and of the account (THR-276) are read with
    /// the schedule (TH190).
    #[must_use]
    pub const fn state(&self) -> (State, Option<Reason>) {
        if self.paused {
            (State::Paused, None)
        } else if self.on_hub_only() && !self.hub_sign_in {
            (State::Broken, Some(Reason::HubSignInMissing))
        } else if self.terms.is_none() {
            (State::Waiting, Some(Reason::TermsNotConfirmed))
        } else {
            (State::Active, None)
        }
    }
}

/// What one trigger did (THR-265 to THR-268, THR-280).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trigger {
    pub id: BotTriggerId,
    pub bot: BotId,
    pub kind: TriggerKind,
    /// A fact that the hub made, never text of GitHub.
    pub reference: String,
    pub repository: Option<RepositoryId>,
    pub author: Option<i64>,
    pub author_login: Option<String>,
    pub at: DateTime<Utc>,
    pub outcome: TriggerOutcome,
    pub reason: Option<Reason>,
    pub thread: Option<Uuid>,
}
