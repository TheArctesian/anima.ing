//! The local protocol between the daemon and the job program (task W4): one connection for each
//! attempt, one JSON line for each message. The value of a secret follows its line as counted bytes,
//! so that no type here holds a value (K10 Section 8).

use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::container::JobLimits;

/// The socket of the job program, in the runtime folder of its system unit.
pub const SOCKET: &str = "/run/anima-jobs/jobs.sock";

/// The system user that exists only for jobs (PRO-065).
pub const USER: &str = "anima-jobs";

/// The most bytes of one line in each direction.
pub const MAX_LINE_BYTES: usize = 16 * 1024;

/// The most bytes of the value of one secret.
pub const MAX_SECRET_BYTES: usize = 64 * 1024;

/// The most bytes of one line of the output of a job (K10 Section 7).
pub const MAX_OUTPUT_LINE_BYTES: usize = 4096;

/// The purposes that a job of this version can get (K10 Section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    JitConfig,
}

impl Purpose {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (text == "jit_config").then_some(Self::JitConfig)
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::JitConfig => "jit_config",
        }
    }
}

/// The steps of a job, from the fixed list of this program (K10 Section 6). A `build` has no recipe
/// that runs in a job yet: its steps come with task A2.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Steps {
    Runner { version: String, sha256: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Job {
    pub id: Uuid,
    pub attempt: u32,
    pub steps: Steps,
    pub limits: JobLimits,
    /// The purposes that the daemon sends after [`Told::Prepared`].
    pub secrets: Vec<Purpose>,
}

/// What the daemon asks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    /// Whether the job program can make the isolation now. `hub` holds the addresses of the hub,
    /// which the network rule must also deny (PRO-064).
    Ready {
        hub: Vec<IpAddr>,
    },
    Prepare {
        job: Box<Job>,
    },
    /// `bytes` bytes of the value follow the line.
    Secret {
        purpose: Purpose,
        bytes: usize,
    },
    Run,
    Stop,
}

/// What a machine deleted, as K10 Section 7 spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deleted {
    Deleted,
    Failed,
    None,
}

impl Deleted {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Deleted => "deleted",
            Self::Failed => "failed",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cleaned {
    pub isolation: Deleted,
    pub checkout: Deleted,
    pub secrets: Deleted,
}

impl Cleaned {
    #[must_use]
    pub fn clean(&self) -> bool {
        [self.isolation, self.checkout, self.secrets]
            .iter()
            .all(|each| *each != Deleted::Failed)
    }
}

/// Why a job ended, as the job program saw it; each is a fixed code of K10 Section 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Succeeded,
    StepFailed,
    ProgramMismatch,
    LimitSeconds,
    LimitMemory,
    LimitDisk,
    Idle,
    Stopped,
    IsolationFailed,
}

/// What the job program tells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "told", rename_all = "snake_case", deny_unknown_fields)]
pub enum Told {
    /// `clean` when no container and no folder of a job is left, which is the clean-up that sets an
    /// `unclean` machine back (K10 Section 9); `ready` when, also, the image is there and the
    /// network rule is in force.
    Ready {
        ready: bool,
        clean: bool,
    },
    /// The isolation exists; the daemon may now ask the hub for the secrets.
    Prepared,
    /// The job program cannot make the isolation now (`no_isolation`).
    NoIsolation,
    /// One line of the output of the job: text from the job, never an instruction (SF-010).
    Line {
        text: String,
    },
    /// The job ended and the job program deletes each thing.
    Exited,
    Ended {
        ending: Ending,
        cleaned: Cleaned,
    },
}
