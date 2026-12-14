//! Screen sharing on Linux with no credential to type (K8 Section 11; LVS-002 to LVS-006). When
//! the hub's `Accepted` names a setup request, the daemon sets krfb up with a new password once
//! for that request and tells the hub the outcome. No log line, error or `Debug` output holds the
//! password (LOG-007).

mod krfb;
mod krfbrc;
mod obscure;
mod password;
mod record;
mod setup;
pub mod switch;
#[cfg(test)]
mod tests;
pub mod wayvnc;

use std::collections::VecDeque;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{RefusalCode, ScreenSharingAsk, VncOutcome, VncReport};
use uuid::Uuid;

pub use krfb::Host;
use record::Record;
use setup::SetupError;

use crate::config::home::Home;
use crate::hub::answer::Answer;
use crate::keys::keeper::Asking;

/// How many finished request IDs the daemon remembers.
const FINISHED: usize = 32;

/// How often the daemon compares krfb's password with the one it wrote (LVS-006).
const DRIFT_CHECK: TimeDelta = TimeDelta::minutes(10);

/// The screen-sharing side of the pusher: the requests it finished and a report the hub has not
/// taken yet.
pub struct ScreenSharing {
    home: Home,
    host: Option<Host>,
    record: Record,
    finished: VecDeque<Uuid>,
    /// A report that the hub did not answer; sent again before anything else.
    owed: Option<VncReport>,
    checked_at: Option<DateTime<Utc>>,
}

/// What became of one report.
enum Told {
    Taken,
    /// The hub answered: the report is not wanted (`STALE` or a different refusal).
    Refused(RefusalCode),
    /// No answer; the report is kept and sent again.
    Kept,
}

impl ScreenSharing {
    /// `host` is `None` when the daemon cannot find the user's folders; each request then fails.
    #[must_use]
    pub fn open(home: &Home, host: Option<Host>) -> Self {
        Self {
            home: home.clone(),
            host,
            record: Record::at(home.clone()),
            finished: VecDeque::new(),
            owed: None,
            checked_at: None,
        }
    }

    /// Acts on the `screenSharing` member of one `Accepted` at `now`: sends what is owed, runs a
    /// request that is not finished, else checks krfb's password for drift (LVS-006).
    pub async fn follow(
        &mut self,
        asking: &Asking<'_>,
        ask: Option<ScreenSharingAsk>,
        now: DateTime<Utc>,
    ) {
        let guard = (!wayvnc::selected(&self.home))
            .then(|| wayvnc::remote_guard(&self.home))
            .flatten();
        let local = guard.is_none() || wayvnc::selected(&self.home);
        if local {
            self.owed = self.owed.take().filter(|report| report.request.is_some());
            if let Some(report) = &mut self.owed {
                report.outcome = VncOutcome::Failed;
                report.password = None;
            }
        }
        if let Some(report) = self.owed.take()
            && matches!(self.tell(asking, report).await, Told::Kept)
        {
            return;
        }
        match ask.map(|ask| ask.set_up) {
            Some(request) if !self.finished.contains(&request) => {
                if local {
                    self.finish(request);
                    self.tell(
                        asking,
                        VncReport {
                            device: asking.device,
                            request: Some(request),
                            outcome: VncOutcome::Failed,
                            password: None,
                        },
                    )
                    .await;
                } else {
                    self.run(asking, Some(request)).await;
                }
            }
            _ if !local => self.check_drift(asking, now).await,
            _ => {}
        }
    }

    /// Sets krfb up with a new password when it no longer holds the one the daemon wrote, and
    /// sends it as the replacement of LVS-006 (`request: null`). At most once each 10 minutes.
    async fn check_drift(&mut self, asking: &Asking<'_>, now: DateTime<Utc>) {
        if wayvnc::selected(&self.home) {
            return;
        }
        if self.checked_at.is_some_and(|at| now - at < DRIFT_CHECK) {
            return;
        }
        self.checked_at = Some(now);
        if self.drifted() {
            report::drifted();
            self.run(asking, None).await;
        }
    }

    /// Whether `krfbrc` holds a password other than the last one the daemon wrote.
    #[must_use]
    pub fn drifted(&self) -> bool {
        let Some(host) = self.host.as_ref().filter(|_| self.record.is_kept()) else {
            return false;
        };
        let stored = match krfbrc::read(&host.krfbrc()) {
            Ok(text) => krfbrc::stored_password(&text),
            Err(error) => {
                report::not_read(error.kind());
                return false;
            }
        };
        self.record
            .drifted(stored.as_deref().map(String::as_str))
            .unwrap_or_else(|error| {
                report::record_unread(&error);
                false
            })
    }

    async fn run(&mut self, asking: &Asking<'_>, request: Option<Uuid>) {
        let outcome = match (&self.host, password::from_os()) {
            (None, _) => Err(SetupError::NoServer),
            (_, None) => Err(SetupError::Password),
            (Some(host), Some(password)) => setup::set_up(host, &self.record, password).await,
        };
        let (outcome, password) = match outcome {
            Ok(password) => (VncOutcome::Set, Some(password)),
            Err(SetupError::NoServer) => (VncOutcome::NoServer, None),
            Err(error) => {
                report::setup_failed(&error);
                (VncOutcome::Failed, None)
            }
        };
        let report = VncReport {
            device: asking.device,
            request,
            outcome,
            password,
        };
        if let Some(request) = request {
            self.finish(request);
        }
        self.tell(asking, report).await;
    }

    /// Sends `report`. A `set` for a request that is no longer open goes again as the
    /// replacement of LVS-006, since krfb holds that password now.
    async fn tell(&mut self, asking: &Asking<'_>, mut report: VncReport) -> Told {
        loop {
            let told = match asking.hub.report_vnc(asking.token, &report).await {
                Answer::Accepted(()) => Told::Taken,
                Answer::Refused(code) => {
                    report::refused(code);
                    Told::Refused(code)
                }
                Answer::Failed(cause) => {
                    report::not_sent(cause);
                    self.owed = Some(report);
                    return Told::Kept;
                }
            };
            if matches!(told, Told::Refused(RefusalCode::Stale))
                && report.outcome == VncOutcome::Set
                && report.request.take().is_some()
            {
                continue;
            }
            return told;
        }
    }

    fn finish(&mut self, request: Uuid) {
        if self.finished.len() == FINISHED {
            self.finished.pop_front();
        }
        self.finished.push_back(request);
    }
}

/// The log lines of screen sharing: by cause or code, never the password (LOG-007).
mod report {
    use daemon_core::wire::RefusalCode;

    use super::SetupError;
    use super::record::RecordError;
    use crate::hub::answer::Cause;

    pub fn setup_failed(error: &SetupError) {
        tracing::warn!(%error, "the screen-sharing setup did not set the VNC password");
    }

    pub fn refused(code: RefusalCode) {
        tracing::warn!(
            code = code.as_str(),
            "the hub refused the screen-sharing report"
        );
    }

    pub fn not_sent(cause: Cause) {
        tracing::warn!(%cause, "the screen-sharing report was not sent; trying again at the next push");
    }

    pub fn drifted() {
        tracing::info!(
            "krfb no longer holds the VNC password that the daemon set; setting a new one"
        );
    }

    pub fn not_read(kind: std::io::ErrorKind) {
        tracing::warn!(%kind, "krfbrc could not be read for the password check");
    }

    pub fn record_unread(error: &RecordError) {
        tracing::warn!(%error, "the record of the VNC password could not be read");
    }
}
