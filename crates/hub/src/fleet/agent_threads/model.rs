use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::DeviceId;

#[derive(sqlx::FromRow)]
pub(super) struct Summary {
    pub id: Uuid,
    /// The node of the thread; `None` for a thread on the hub (R-NEW-botruns).
    pub device_id: Option<DeviceId>,
    pub program: String,
    pub state: String,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
    pub repository: Option<String>,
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
