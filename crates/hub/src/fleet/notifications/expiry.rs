//! The warning before the certificate of a route ends (CHK-007, NOT-006, task H22): the kind
//! `CertificateExpiry` and the thresholds of the installation (D-22), sent to the channels that
//! are on by default, as a reminder is (NOT-003). A route has no check, so the caller keeps the
//! threshold already announced for each certificate.

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, NewOutbox, NotificationKind, OutboxId, store};
use crate::text::clean;

const NAME_CHARS: usize = 200;

/// A certificate that may end soon, and the smallest threshold already announced for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expiring<'a> {
    /// What the certificate is for, such as the name of a route.
    pub subject: &'a str,
    pub not_after: DateTime<Utc>,
    pub warned_days: Option<u16>,
}

/// Queues one warning when the certificate crossed a threshold below the one announced.
/// Returns the threshold to keep as announced, or `None` when nothing was due.
///
/// # Errors
/// `Database` when a read or a write fails.
pub async fn warn_expiring(
    conn: &mut PgConnection,
    expiring: Expiring<'_>,
    now: DateTime<Utc>,
) -> Result<Option<u16>, Error> {
    let thresholds = store::installation_settings(&mut *conn)
        .await?
        .certificate_days;
    let days_left = whole_days(expiring.not_after, now);
    let Some(threshold) = due(days_left, &thresholds, expiring.warned_days) else {
        return Ok(None);
    };
    let payload = json!({
        "device": clean(expiring.subject, NAME_CHARS),
        "check": "certificate",
        "at": now.to_rfc3339(),
        "days": days_left,
    });
    for channel in store::on_by_default(&mut *conn).await? {
        let row = NewOutbox {
            id: OutboxId::from(Uuid::now_v7()),
            channel,
            check: None,
            kind: NotificationKind::CertificateExpiry,
            payload: payload.clone(),
        };
        store::insert_outbox(conn, &row, now).await?;
    }
    Ok(Some(threshold))
}

/// The smallest threshold that `days_left` is below, when it is below `warned_days` too: one
/// warning for each threshold of one certificate, never two.
pub(super) fn due(days_left: u32, thresholds: &[u16], warned_days: Option<u16>) -> Option<u16> {
    thresholds
        .iter()
        .copied()
        .filter(|threshold| days_left < u32::from(*threshold))
        .filter(|threshold| warned_days.is_none_or(|warned| *threshold < warned))
        .min()
}

fn whole_days(not_after: DateTime<Utc>, at: DateTime<Utc>) -> u32 {
    u32::try_from((not_after - at).num_days()).unwrap_or(0)
}
