//! A failed install or update of an application in the outbox (HOST-036, NOT-001). It follows a
//! reminder: the hub words the title and the body, and each channel that is on by default gets it.
//! It names the application, the machine and the reason code, never a line of a log (CR-14,
//! LOG-007).

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, NewOutbox, NotificationKind, OutboxId, store};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationFailed {
    /// The Compose project of the application, as the list of Applications names it.
    pub application: String,
    pub machine: String,
    /// `true` for an update, `false` for an install.
    pub update: bool,
    /// A fixed code (K10 Section 7); `None` when the machine gave none.
    pub reason: Option<String>,
}

impl ApplicationFailed {
    fn title(&self) -> String {
        let what = if self.update { "update" } else { "install" };
        format!("The {what} of {} failed", self.application)
    }

    fn body(&self) -> String {
        let what = if self.update { "update" } else { "install" };
        let reason = self.reason.as_deref().unwrap_or("none");
        format!(
            "The {what} of {} on {} failed. Reason: {reason}. Open the application in Hosting to see its history.",
            self.application, self.machine
        )
    }
}

/// Queues one row for each channel that is on by default; returns the number of rows.
///
/// # Errors
/// `Database` when a read or a write fails.
pub async fn queue_application_failed(
    conn: &mut PgConnection,
    (notice, now): (&ApplicationFailed, DateTime<Utc>),
) -> Result<u32, Error> {
    let mut rows = 0;
    for channel in store::on_by_default(&mut *conn).await? {
        let row = NewOutbox {
            id: OutboxId::from(Uuid::now_v7()),
            channel,
            check: None,
            kind: NotificationKind::ApplicationFailed,
            payload: json!({
                "title": notice.title(),
                "body": notice.body(),
                "device": notice.machine,
            }),
        };
        store::insert_outbox(conn, &row, now).await?;
        rows += 1;
    }
    Ok(rows)
}
