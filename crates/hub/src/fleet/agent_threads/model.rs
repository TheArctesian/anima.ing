use chrono::{DateTime, Utc};
use daemon_core::wire::ThreadMarks;
use sqlx::types::Json;
use uuid::Uuid;

use crate::ids::DeviceId;

#[derive(sqlx::FromRow)]
pub(super) struct Summary {
    pub id: Uuid,
    /// The node of the thread; `None` for a thread on the hub (R-778).
    pub device_id: Option<DeviceId>,
    pub program: String,
    pub state: String,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
    pub repository: Option<String>,
    /// The newest prompt, or the start of the thread.
    pub prompted_at: DateTime<Utc>,
    pub marks: Json<ThreadMarks>,
    /// The newest `asked` entry that is still open while the thread needs the person (TH185).
    pub asked: Option<serde_json::Value>,
}

/// The open question of a thread: the request it names, its text and its choices (TH185).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Question {
    pub request: Uuid,
    pub text: String,
    pub choices: Vec<String>,
}

#[derive(sqlx::FromRow)]
pub(super) struct Entry {
    pub sequence: i64,
    pub content: serde_json::Value,
}

#[derive(Default)]
pub(super) struct Filter {
    pub device: Option<DeviceId>,
    pub program: Option<String>,
    pub project: Option<String>,
    pub state: Option<String>,
    pub after: Option<(DateTime<Utc>, Uuid)>,
}

/// The last turn of a thread on a node, from what its daemon uploaded.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub(in crate::fleet) struct LastTurn {
    /// The state of the thread now (K8), for example `idle` or `stopped`.
    pub state: String,
    /// How the last turn that ended did: `completed`, `interrupted` or `failed`; `None` when no
    /// turn ended.
    pub outcome: Option<String>,
    /// How the program ended, in the word of its daemon (K9 Section 4.2): `finished`, `error`,
    /// `killed` or `asked`; `None` while it runs, and when the daemon does not say it.
    pub end: Option<String>,
    /// A prompt or a turn came after that end.
    pub work_after: bool,
    /// A thread below this one works, or its report was no turn of its parent yet.
    pub child_works: bool,
}
