//! Confirm each apply phase and bound local work by the last acknowledged lease.
use std::{future::Future, pin::Pin, pin::pin, time::Duration};

use chrono::Utc;
use daemon_core::wire::{Held, LogPart, RefusalCode, Reported, WorkState, WorkType};
use tokio::time::{self, Instant};

use super::{End, cancel::Cancel, reports};
use crate::{
    hub::answer::Answer,
    runtime::source_work::hosting::execution::{Authority, relinquished},
};

const HEARTBEAT: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_millis(250);
/// The most output lines of one failed apply, as the applications program sends them.
const OUTPUT_LINES: usize = 40;
const OUTPUT_LINE_BYTES: usize = 400;

pub(super) struct Lease<'a> {
    authority: &'a Authority,
    item: Held,
    until: Instant,
    deadline: Instant,
    report_at: Instant,
    /// K10 Section 7, container types: the lines that the hub has not taken yet, and the end of its log.
    lines: String,
    log_end: u64,
    kind: WorkType,
    /// The cancel of an `application_apply` (K10 Section 6.4.6, HOST-070).
    pub(super) cancel: Cancel,
}

impl<'a> Lease<'a> {
    pub(super) fn new(
        (authority, item): (&'a Authority, Held),
        initial: daemon_core::wire::Lease,
        lifetime: Duration,
        kind: WorkType,
    ) -> Self {
        let now = Instant::now();
        Self {
            authority,
            item,
            until: projected(initial),
            deadline: now + lifetime,
            report_at: now,
            lines: String::new(),
            log_end: 0,
            kind,
            cancel: Cancel::new(kind),
        }
    }

    pub(super) fn end(&self) -> Instant {
        self.until.min(self.deadline)
    }

    /// Adds a line of the step to the next report: only a fixed code, never output of Docker or text of a file (K10 Section 7).
    pub(super) fn step(&mut self, code: &'static str) {
        if self.kind == WorkType::ApplicationApply {
            self.lines.push_str(&step_line(code));
        }
    }

    /// Adds the end of the Docker output of a failed apply that the applications program sent, one
    /// output line for each of its lines, after the redaction of this daemon (K10 Section 7, LOG-007).
    pub(super) fn output(&mut self, text: &str) -> Result<(), End> {
        if self.kind != WorkType::ApplicationApply {
            return Err(End::Failed("orphan"));
        }
        for line in text.lines().take(OUTPUT_LINES) {
            self.lines.push_str(&output_line(line));
        }
        Ok(())
    }

    pub(super) async fn confirm(&mut self, phase: WorkState) -> Result<Reported, End> {
        let report = self.report(phase);
        let sent = self.lines.len();
        let started = Instant::now();
        let ack = time::timeout_at(self.end(), async {
            loop {
                match reports::send(&self.authority.hub, &self.authority.token, &report).await {
                    Answer::Accepted(ack) => return Ok(ack),
                    Answer::Refused(code) if relinquished(code) => return Err(End::Lost),
                    Answer::Refused(RefusalCode::Unavailable) => time::sleep(RETRY).await,
                    _ => return Err(End::Failed("orphan")),
                }
            }
        })
        .await
        .map_err(|_| End::Expired)??;
        if let Some(end) = ack.stop.and_then(|order| self.cancel.on_stop(order.reason)) {
            return Err(end);
        }
        self.lines.drain(..sent);
        self.log_end = ack.log_end.unwrap_or(self.log_end + sent as u64);
        self.until = projected(ack.lease);
        self.report_at = started + HEARTBEAT;
        if self.end() <= Instant::now() {
            return Err(End::Expired);
        }
        Ok(ack)
    }

    fn report(&self, phase: WorkState) -> daemon_core::wire::WorkReport {
        let mut report = reports::phase(self.item, phase);
        if !self.lines.is_empty() {
            report.log = Some(LogPart {
                from: self.log_end,
                text: self.lines.clone(),
            });
        }
        report
    }

    pub(super) async fn while_held<T>(
        &mut self,
        phase: WorkState,
        future: impl Future<Output = T>,
    ) -> Result<T, End> {
        let mut future = pin!(future);
        loop {
            if let Some(value) = self.until_asked(phase, future.as_mut()).await? {
                return Ok(value);
            }
        }
    }

    /// As [`Self::while_held`], and none when the hub asks a cancel that the daemon must send to
    /// the program (K10 Section 6.4.6): `future` is not dropped, so a frame is never cut.
    pub(super) async fn until_asked<T>(
        &mut self,
        phase: WorkState,
        mut future: Pin<&mut impl Future<Output = T>>,
    ) -> Result<Option<T>, End> {
        loop {
            tokio::select! {
                biased;
                () = time::sleep_until(self.end()) => return Err(End::Expired),
                value = &mut future => return Ok(Some(value)),
                () = time::sleep_until(self.report_at) => {
                    self.confirm(phase).await?;
                    if self.cancel.asked() {
                        return Ok(None);
                    }
                }
            }
        }
    }
}

fn projected(lease: daemon_core::wire::Lease) -> Instant {
    let left = (lease.until - Utc::now()).to_std().unwrap_or_default();
    Instant::now() + left.min(Duration::from_secs(90))
}

/// One line of a step of `application_apply`, in the one form that the hub keeps for a host item.
fn step_line(code: &'static str) -> String {
    format!("application_apply step={code}\n")
}

/// One output line: the text with no control character, nothing that changes the direction of
/// text, and no value that the redaction crate finds; the hub cleans it again before it stores it.
fn output_line(text: &str) -> String {
    let visible: String = text
        .chars()
        .filter(|&c| {
            c == '\t'
                || !(c.is_control()
                    || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'))
        })
        .collect();
    let mut redacted = redaction::redact_text(&visible);
    let mut cut = redacted.len().min(OUTPUT_LINE_BYTES);
    while !redacted.is_char_boundary(cut) {
        cut -= 1;
    }
    redacted.truncate(cut);
    format!("application_apply output: {redacted}\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_output_line_carries_no_control_character_and_a_fixed_prefix() {
        assert_eq!(
            super::output_line("pull \u{1b}denied\u{202e} for x"),
            "application_apply output: pull denied for x\n"
        );
    }

    #[test]
    fn r_new_h58k1_a_step_line_holds_only_the_fixed_code() {
        assert_eq!(
            super::step_line("pull_and_start"),
            "application_apply step=pull_and_start\n"
        );
    }
}

#[cfg(test)]
mod work_types {
    use super::{Authority, Duration, Lease};
    use crate::hub::HubClient;
    use chrono::{TimeDelta, Utc};
    use daemon_core::wire::{DaemonToken, Held, WorkState, WorkType};
    use std::sync::Arc;
    use uuid::Uuid;

    #[tokio::test]
    async fn only_a_managed_apply_sends_progress_logs_to_the_hub() {
        let authority = Authority {
            hub: Arc::new(
                HubClient::new(
                    "http://127.0.0.1:9/".parse().unwrap(),
                    Duration::from_secs(1),
                )
                .unwrap(),
            ),
            token: Arc::new(DaemonToken::from_random([43; 32])),
        };
        for kind in [
            WorkType::ApplicationApply,
            WorkType::ApplicationBack,
            WorkType::AdoptedApply,
        ] {
            let item = Held {
                id: Uuid::now_v7(),
                attempt: 1,
            };
            let initial = daemon_core::wire::Lease {
                until: Utc::now() + TimeDelta::seconds(90),
            };
            let mut lease = Lease::new((&authority, item), initial, Duration::from_secs(60), kind);
            lease.step("pull_and_start");
            lease.step("check_health");
            let output = lease.output("pull denied");
            let report = lease.report(WorkState::Finishing);
            if kind == WorkType::ApplicationApply {
                assert!(output.is_ok());
                let log = report.log.unwrap();
                assert!(log.text.contains("application_apply step=check_health"));
                assert!(log.text.contains("application_apply output: pull denied"));
            } else {
                assert!(output.is_err(), "output is not permitted for {kind:?}");
                assert!(report.log.is_none(), "the hub refuses logs for {kind:?}");
            }
        }
    }
}

#[cfg(test)]
mod cancel;
#[cfg(test)]
mod stop;
