//! The cadence of the report of the updater of Anima OS (R-905, K8 Section 4 `osUpdate`): a read
//! of the status each minute, handed to the pusher when it changed, and again each 15 minutes so
//! that a report that a `MALFORMED` batch dropped comes back.

use std::time::Duration;

use daemon_core::wire::BatchOsUpdate;
use tokio::time::Instant;

/// How long the pusher may go without the report after a batch with it was `MALFORMED`.
const SEND_AGAIN: Duration = Duration::from_mins(15);

/// Reads the status each minute and hands each report that is [`due`] to the pusher, until the
/// pusher stops.
#[cfg(target_os = "linux")]
pub(in crate::runtime) async fn send_reports(
    events: tokio::sync::mpsc::Sender<crate::push::Event>,
) {
    use crate::{push::Event, readers::os_update};
    /// The socket of the image (`os/modules/updates.nix`).
    const STATUS_SOCKET: &str = "/run/anima-update-status.sock";
    let mut ticks = tokio::time::interval(Duration::from_mins(1));
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut sent: Option<(Option<BatchOsUpdate>, Instant)> = None;
    let mut failing = false;
    loop {
        ticks.tick().await;
        let socket = std::path::Path::new(STATUS_SOCKET);
        let read = match os_update::read(socket, chrono::Utc::now()).await {
            Ok(read) => {
                failing = false;
                read
            }
            Err(error) => {
                if !failing {
                    crate::report::os_update_unreadable(&error);
                }
                failing = true;
                None
            }
        };
        let now = Instant::now();
        if due(sent.as_ref(), read.as_ref(), now) {
            if events.send(Event::OsUpdate(read.clone())).await.is_err() {
                return;
            }
            sent = Some((read, now));
        }
    }
}

/// Whether `read` goes to the pusher at `now`, after `sent` was sent: when it differs, or when a
/// report waited [`SEND_AGAIN`] since its last send. No report is sent once.
fn due(
    sent: Option<&(Option<BatchOsUpdate>, Instant)>,
    read: Option<&BatchOsUpdate>,
    now: Instant,
) -> bool {
    sent.is_none_or(|(before, at)| {
        before.as_ref() != read
            || (read.is_some() && now.saturating_duration_since(*at) >= SEND_AGAIN)
    })
}

#[cfg(test)]
mod tests {
    use super::{BatchOsUpdate, Duration, Instant, SEND_AGAIN, due};

    fn report() -> BatchOsUpdate {
        serde_json::from_str(r#"{"boot":"current","release":"20261217033000"}"#).unwrap()
    }

    /// R-905: a changed status goes at once, the same one each 15 minutes, no report once.
    #[test]
    fn r_905_the_report_goes_when_it_changed_or_after_15_minutes() {
        let at = Instant::now();
        let read = report();
        assert!(due(None, None, at), "the first read, even with no report");
        let sent = (Some(read.clone()), at);
        assert!(!due(Some(&sent), Some(&read), at + Duration::from_mins(1)));
        assert!(due(Some(&sent), None, at + Duration::from_mins(1)));
        assert!(due(Some(&sent), Some(&read), at + SEND_AGAIN));
        let none = (None, at);
        assert!(
            !due(Some(&none), None, at + SEND_AGAIN),
            "no report is not sent again"
        );
    }
}
