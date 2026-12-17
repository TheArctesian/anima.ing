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
    pub local_model: Option<String>,
    pub repository: Option<String>,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
    /// When the session was imported into Code (OD-THR148 A); `None` when it is not.
    pub imported_at: Option<DateTime<Utc>>,
    /// False when the node no longer lists the session; only an imported one stays then.
    pub listed: bool,
}

#[derive(Default)]
pub(super) struct Filter {
    pub device: Option<DeviceId>,
    pub program: Option<String>,
    pub project: Option<String>,
    pub imported: Option<bool>,
    pub after: Option<(DateTime<Utc>, Uuid)>,
}
