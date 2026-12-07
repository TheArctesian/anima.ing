//! One job that the daemon holds (K10 Sections 7, 8 and 11): the reports that keep its lease, the
//! secrets after its isolation exists, the stop of the hub, the end of a job that cannot reach the
//! hub (SF-005), and the final report with what the clean-up deleted.

use std::{path::Path, time::Duration};

use daemon_core::{
    wire::{DaemonToken, Held, RefusalCode, WorkJob, WorkReport, WorkResult, WorkState},
    work::{
        holding::{self, Answered, Held as Why, Next, REPORT_EVERY},
        socket::{Ask, Cleaned, Deleted, Ending, Told},
    },
};
use tokio::{sync::mpsc, time::Instant};
use zeroize::Zeroizing;

use super::{
    client::{Session, tell},
    lines::{Log, clean},
};
use crate::{hub::answer::Answer, runtime::HubTarget};

/// How long a final report that the hub did not take is sent again.
const FINAL_TRIES: u32 = 40;

/// What the hub and the jobs program said, in the order that they said it.
enum Heard {
    Told(Option<Told>),
    Tick,
}

/// The attempt from the run to its final report.
pub(super) struct Holder<'a> {
    pub(super) target: &'a HubTarget,
    pub(super) token: &'a DaemonToken,
    pub(super) job: &'a WorkJob,
    /// The values that must not reach the hub in the log.
    pub(super) hidden: Vec<Zeroizing<String>>,
    pub(super) log: Log,
    pub(super) state: WorkState,
    pub(super) why: Why,
    pub(super) last_reached: Instant,
    pub(super) started: Instant,
}

impl Holder<'_> {
    pub(super) fn held(&self) -> Held {
        Held {
            id: self.job.id,
            attempt: self.job.attempt,
        }
    }

    /// Sends one report with the next part of the log, and reads the answer.
    pub(super) async fn report(&mut self, result: Option<WorkResult>) -> Answered {
        let part = self.log.part();
        let report = WorkReport {
            id: self.job.id,
            attempt: self.job.attempt,
            state: self.state,
            log: part.clone(),
            result,
            progress: None,
            device: None,
        };
        let Ok(body) = serde_json::to_value(&report) else {
            return Answered::Malformed;
        };
        match self.target.hub.report_work(self.token, &body).await {
            Answer::Accepted(reported) => {
                self.last_reached = Instant::now();
                self.log.taken(part.as_ref(), reported.log_end);
                Answered::Reported {
                    stop: reported.stop.is_some(),
                }
            }
            Answer::Refused(RefusalCode::NotHolder) => Answered::NotHolder,
            Answer::Refused(
                RefusalCode::TokenRefused | RefusalCode::WrongDevice | RefusalCode::WorkOff,
            ) => Answered::Refused,
            Answer::Refused(RefusalCode::Malformed | RefusalCode::TooLarge) => Answered::Malformed,
            Answer::Refused(_) | Answer::Failed(_) => Answered::Unreachable,
        }
    }

    /// The decision of K10 after one answer; `Some(false)` when the hub takes no later report.
    pub(super) fn decide(&mut self, answered: Answered) -> Option<bool> {
        let orphan = Duration::from_secs(self.job.limits.orphan_seconds);
        let unreached = self.last_reached.elapsed();
        match holding::next(self.job.work_type, answered, unreached, orphan) {
            Next::Go => None,
            Next::Stop { report } => {
                if self.why == Why::Ran {
                    self.why = Why::StopTold;
                }
                Some(report)
            }
            Next::Orphan => {
                self.why = Why::Orphan;
                Some(true)
            }
        }
    }

    /// Runs the job until the jobs program says that it ended, and reports the whole time. The
    /// flag is false when the hub takes no later report of this attempt.
    pub(super) async fn run(&mut self, session: Session) -> ((Ending, Cleaned), bool) {
        let Session { reader, mut writer } = session;
        let (sender, mut heard) = mpsc::channel(256);
        let reading = tokio::spawn(async move {
            let mut reader = reader;
            loop {
                let told = anima_jobs::frame::read::<Told>(&mut reader)
                    .await
                    .ok()
                    .flatten();
                let ended = told.is_none() || matches!(told, Some(Told::Ended { .. }));
                if sender.send(told).await.is_err() || ended {
                    return;
                }
            }
        });
        let mut ticks = tokio::time::interval(REPORT_EVERY);
        let mut reports = true;
        let mut stopping = self.why != Why::Ran;
        let ended = loop {
            let turn = tokio::select! {
                told = heard.recv() => Heard::Told(told.flatten()),
                _ = ticks.tick() => Heard::Tick,
            };
            match turn {
                Heard::Told(Some(Told::Line { text })) => {
                    let hidden: Vec<&str> =
                        self.hidden.iter().map(|value| value.as_str()).collect();
                    self.log.add(&clean(&text, &hidden));
                }
                Heard::Told(Some(Told::Exited)) => self.state = WorkState::Finishing,
                Heard::Told(Some(Told::Ended { ending, cleaned })) => break (ending, cleaned),
                Heard::Told(_) => break lost(),
                Heard::Tick if reports => {
                    let answered = self.report(None).await;
                    if let Some(report) = self.decide(answered) {
                        reports = report;
                        stopping = true;
                    }
                }
                Heard::Tick => {}
            }
            if stopping && tell(&mut writer, &Ask::Stop).await {
                stopping = false;
            }
        };
        reading.abort();
        (ended, reports)
    }

    /// Sends the rest of the log in the state of now, then the final report; an orphan sends it
    /// until the hub answers again.
    pub(super) async fn finish(&mut self, ending: Ending, cleaned: Cleaned) {
        let seconds = self.started.elapsed().as_secs();
        let (state, result) = holding::result(ending, self.why, cleaned, seconds);
        let mut flushes = 0;
        while (self.log.part().is_some() || flushes == 0) && flushes < FINAL_TRIES {
            flushes += 1;
            match self.report(None).await {
                Answered::Reported { .. } | Answered::Malformed => {}
                Answered::Unreachable => break,
                Answered::NotHolder | Answered::Refused => return,
            }
        }
        self.state = state;
        for _ in 0..FINAL_TRIES {
            if self.report(Some(result.clone())).await != Answered::Unreachable {
                return;
            }
            tokio::time::sleep(REPORT_EVERY).await;
        }
    }
}

/// The connection ended before the jobs program said what it deleted: the machine cannot say that
/// each thing is gone, so it is `unclean` until a clean-up succeeds (K10 Section 9).
const fn lost() -> (Ending, Cleaned) {
    (
        Ending::IsolationFailed,
        Cleaned {
            isolation: Deleted::Failed,
            checkout: Deleted::Failed,
            secrets: Deleted::Failed,
        },
    )
}

/// The flag of the machine after a clean-up.
pub(super) fn after_clean(dir: &Path, cleaned: Cleaned) {
    if !cleaned.clean()
        && let Err(error) = crate::work_machine::set_unclean(dir, true)
    {
        tracing::warn!(%error, "The unclean flag of the machine could not be written.");
    }
}
