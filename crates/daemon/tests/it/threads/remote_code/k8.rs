use std::fmt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, header::AUTHORIZATION};
use chrono::{TimeDelta, Utc};
use daemon_core::wire::{EnrolRequest, Enrolled, Renewed, ThreadSummaries};
use tokio::sync::Notify;

use super::{DEVICE, DaemonToken, Hub, Json, Router, State, post, protected};

// The trace records fixed classifications and revisions. It never formats headers or credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CredentialKind {
    Original,
    Rotated,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReportKind {
    Preparing,
    Running,
    Finishing,
    Done,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    RenewalReply,
    RotatedK8Request,
    NonemptyK8Summary,
    RotatedNonemptyK8Summary,
    IdleK8Summary(CredentialKind),
    K8ReceiptReply,
    WorkReport(ReportKind, CredentialKind),
    DoneReport,
    FirstCommandPoll,
    FirstEligibleCommandPoll,
    FirstCommandReceipt,
    SecondCommandReceipt,
}

#[derive(Debug, Default)]
struct PollTrace {
    arrived: u32,
    arrived_after_done: u32,
    returned_empty: u32,
    last_arrival: Option<Duration>,
    last_empty_reply: Option<Duration>,
}

pub(super) struct Renewal {
    allow: Notify,
    observed: Notify,
    started: Instant,
    phases: Mutex<Vec<(Phase, Duration)>>,
    polls: Mutex<PollTrace>,
    idle_revisions: Mutex<Option<(i64, i64)>>,
}

impl Default for Renewal {
    fn default() -> Self {
        Self {
            allow: Notify::new(),
            observed: Notify::new(),
            started: Instant::now(),
            phases: Mutex::default(),
            polls: Mutex::default(),
            idle_revisions: Mutex::default(),
        }
    }
}

impl fmt::Debug for Renewal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("renewal fixture")
            .field("elapsed", &self.started.elapsed())
            .field("first_seen", &*self.phases.lock().unwrap())
            .field("polls", &*self.polls.lock().unwrap())
            .field(
                "last_idle_summary_count_and_row_revisions",
                &*self.idle_revisions.lock().unwrap(),
            )
            .finish_non_exhaustive()
    }
}

impl Renewal {
    pub(super) fn allow(&self) {
        self.allow.notify_one();
    }

    pub(super) async fn observe(&self) {
        tokio::time::timeout(Duration::from_secs(40), self.observed.notified())
            .await
            .unwrap_or_else(|_| {
                panic!("the rotated credential should reach the protected K8 publisher: {self:?}")
            });
    }

    fn mark(&self, phase: Phase) {
        let mut phases = self.phases.lock().unwrap();
        if !phases.iter().any(|(seen, _)| *seen == phase) {
            phases.push((phase, self.started.elapsed()));
        }
    }
}

pub(super) fn mark(hub: &Hub, phase: Phase) {
    if let Some(renewal) = &hub.3 {
        renewal.mark(phase);
    }
}

pub(super) fn idle_summary(hub: &Hub, headers: &HeaderMap, summary: &ThreadSummaries) {
    if let (Some(renewal), Some(row)) = (&hub.3, summary.summaries.first()) {
        renewal.mark(Phase::IdleK8Summary(credential_kind(headers)));
        *renewal.idle_revisions.lock().unwrap() = Some((summary.count_revision, row.revision));
    }
}

pub(super) fn work_report(hub: &Hub, headers: &HeaderMap, state: Option<&str>) {
    if let Some(renewal) = &hub.3 {
        let kind = match state {
            Some("preparing") => ReportKind::Preparing,
            Some("running") => ReportKind::Running,
            Some("finishing") => ReportKind::Finishing,
            Some("done") => ReportKind::Done,
            _ => ReportKind::Other,
        };
        renewal.mark(Phase::WorkReport(kind, credential_kind(headers)));
    }
}

fn credential_kind(headers: &HeaderMap) -> CredentialKind {
    if uses(headers, 3) {
        CredentialKind::Original
    } else if uses(headers, 4) {
        CredentialKind::Rotated
    } else {
        CredentialKind::Other
    }
}

pub(super) fn command_poll_arrived(hub: &Hub, done: bool) {
    if let Some(renewal) = &hub.3 {
        renewal.mark(Phase::FirstCommandPoll);
        let mut polls = renewal.polls.lock().unwrap();
        polls.arrived += 1;
        polls.arrived_after_done += u32::from(done);
        polls.last_arrival = Some(renewal.started.elapsed());
    }
}

pub(super) fn command_poll_empty(hub: &Hub) {
    if let Some(renewal) = &hub.3 {
        let mut polls = renewal.polls.lock().unwrap();
        polls.returned_empty += 1;
        polls.last_empty_reply = Some(renewal.started.elapsed());
    }
}

pub(super) fn routes(router: Router<Hub>) -> Router<Hub> {
    router
        .route("/daemon/v1/enrol", post(enrol))
        .route("/daemon/v1/renew", post(renew))
}

async fn enrol(State(hub): State<Hub>, Json(request): Json<EnrolRequest>) -> Json<Enrolled> {
    assert!(
        request.code.expose() == protected::CODE,
        "unexpected fixture enrollment code"
    );
    Json(Enrolled {
        device: DEVICE,
        device_name: "fixture".to_owned(),
        token: DaemonToken::from_random([3; 32]),
        expires_at: Utc::now()
            + if hub.3.is_some() {
                TimeDelta::days(30) - TimeDelta::seconds(1)
            } else {
                TimeDelta::days(180)
            },
        hub: None,
    })
}

async fn renew(State(hub): State<Hub>, headers: HeaderMap) -> Json<Renewed> {
    assert!(
        uses(&headers, 3),
        "incorrect credential for fixture renewal"
    );
    hub.3
        .as_ref()
        .expect("this fixture does not renew")
        .allow
        .notified()
        .await;
    mark(&hub, Phase::RenewalReply);
    Json(Renewed {
        token: DaemonToken::from_random([4; 32]),
        expires_at: Utc::now() + TimeDelta::days(180),
    })
}

pub(super) fn observe_renewed(renewal: Option<&Renewal>, headers: &HeaderMap) -> bool {
    if let Some(renewal) = renewal
        && uses(headers, 4)
    {
        renewal.mark(Phase::RotatedK8Request);
        renewal.observed.notify_one();
        return true;
    }
    false
}

fn uses(headers: &HeaderMap, marker: u8) -> bool {
    let token = DaemonToken::from_random([marker; 32]);
    headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        == Some(format!("Bearer {}", token.expose()).as_str())
}
