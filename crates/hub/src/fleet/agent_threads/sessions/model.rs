use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::DeviceId;

/// One stored reference to a session of a node: no content of the session (THR-287).
#[derive(Clone, Debug, sqlx::FromRow)]
pub(super) struct Reference {
    pub id: Uuid,
    pub device_id: DeviceId,
    pub program: String,
    pub session_id: String,
    pub repository: Option<String>,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
}

#[derive(Default)]
pub(super) struct Filter {
    pub device: Option<DeviceId>,
    pub program: Option<String>,
    pub project: Option<String>,
    pub after: Option<(DateTime<Utc>, Uuid)>,
}
