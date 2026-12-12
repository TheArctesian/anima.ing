#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql derives generate async trait impls"
)]

use crate::work::catalogue::overrides::CatalogueOverridePlan;
use async_graphql::{Enum, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::ApplicationHealth;
use sqlx::PgPool;

use super::store::{Request, checks};
use crate::api_errors::internal;
use crate::work::jobs::catalogue_overrides as work;
use crate::work::{hosting::graphql::HostingReviewBlocker, jobs::graphql::WorkJobState};

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum CatalogueOverrideRequestState {
    PendingReview,
    Expired,
    Queued,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum CatalogueOverrideAdmissionState {
    NotChecked,
    Checking,
    Checked,
    Refused,
    Unavailable,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum CatalogueOverrideAdmissionReason {
    UnsupportedMachine,
    StaleReport,
    CheckExpired,
    PolicyChanged,
    ManagementDisabled,
    NetworkGrantRequired,
    HostPortInUse,
    ProjectExists,
    Capacity,
    InventoryIncomplete,
    ProbeFailed,
}

#[derive(SimpleObject)]
pub(super) struct CatalogueOverrideAdmission {
    pub state: CatalogueOverrideAdmissionState,
    pub reason: Option<CatalogueOverrideAdmissionReason>,
    pub read_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum CatalogueOverrideOutcome {
    CheckExpired,
    PolicyChanged,
    HostPortInUse,
    ProjectExists,
    FileMismatch,
    EngineStartRefused,
    ApplyFailed,
    OutcomeUnconfirmed,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum CatalogueOverrideHealth {
    Healthy,
    Unhealthy,
    NoCheck,
    Unknown,
}

#[derive(SimpleObject)]
pub(super) struct CatalogueOverrideRequest {
    id: ID,
    revision: i32,
    expires_at: DateTime<Utc>,
    state: CatalogueOverrideRequestState,
    blocker: Option<HostingReviewBlocker>,
    review_path: String,
    application_id: ID,
    plan: CatalogueOverridePlan,
    admission: CatalogueOverrideAdmission,
    job_id: Option<ID>,
    pub job_state: Option<WorkJobState>,
    pub outcome: Option<CatalogueOverrideOutcome>,
    pub health: Option<CatalogueOverrideHealth>,
}

pub(super) async fn from_request(
    db: &PgPool,
    row: Request,
    now: DateTime<Utc>,
    (local, reviewer): (bool, bool),
) -> Result<CatalogueOverrideRequest> {
    let probe = checks::latest(db, row.id).await.map_err(internal)?;
    let job = match row.queued_job_id {
        Some(id) => work::apply_status(db, id).await.map_err(internal)?,
        None => None,
    };
    let mut request = build(row, now, local, status(probe, now, reviewer));
    if let Some(job) = job {
        request.job_state = Some(job.state.into());
        request.health = job
            .result
            .as_ref()
            .and_then(|result| result.health)
            .map(|health| match health {
                ApplicationHealth::Healthy => CatalogueOverrideHealth::Healthy,
                ApplicationHealth::Unhealthy => CatalogueOverrideHealth::Unhealthy,
                ApplicationHealth::NoCheck => CatalogueOverrideHealth::NoCheck,
                ApplicationHealth::Unknown | ApplicationHealth::NotWaited => {
                    CatalogueOverrideHealth::Unknown
                }
            });
        request.outcome = job
            .reason
            .as_deref()
            .map(|reason| outcome(reason, reviewer));
    }
    Ok(request)
}

pub(super) fn unsupported(row: Request, now: DateTime<Utc>) -> CatalogueOverrideRequest {
    build(
        row,
        now,
        true,
        CatalogueOverrideAdmission {
            state: CatalogueOverrideAdmissionState::Unavailable,
            reason: Some(CatalogueOverrideAdmissionReason::UnsupportedMachine),
            read_at: None,
            expires_at: None,
        },
    )
}

fn build(
    row: Request,
    now: DateTime<Utc>,
    local: bool,
    admission: CatalogueOverrideAdmission,
) -> CatalogueOverrideRequest {
    let (state, blocker) = if row.queued_job_id.is_some() {
        (CatalogueOverrideRequestState::Queued, None)
    } else if now >= row.expires_at {
        (CatalogueOverrideRequestState::Expired, None)
    } else {
        (
            CatalogueOverrideRequestState::PendingReview,
            Some(super::super::graphql::review_blocker(local)),
        )
    };
    CatalogueOverrideRequest {
        id: ID(row.id.to_string()),
        revision: row.revision,
        expires_at: row.expires_at,
        state,
        blocker,
        review_path: format!("/hosting/catalogue/overrides/{}", row.id),
        application_id: ID(row.application_id.to_string()),
        plan: row.projection.0,
        admission,
        job_id: row.queued_job_id.map(|id| ID(id.to_string())),
        job_state: None,
        outcome: None,
        health: None,
    }
}

fn status(
    check: Option<checks::Check>,
    now: DateTime<Utc>,
    reviewer: bool,
) -> CatalogueOverrideAdmission {
    use CatalogueOverrideAdmissionState as State;
    let Some(check) = check else {
        return CatalogueOverrideAdmission {
            state: State::NotChecked,
            reason: None,
            read_at: None,
            expires_at: None,
        };
    };
    let (state, reason) = if check.outstanding(now) {
        (State::Checking, None)
    } else if check.admission_id.is_some() {
        if check.valid_until.is_some_and(|until| now < until) {
            (State::Checked, None)
        } else {
            (
                State::Unavailable,
                Some(CatalogueOverrideAdmissionReason::CheckExpired),
            )
        }
    } else if reviewer && let Some(reason) = check.reason.as_deref() {
        (State::Refused, Some(admission_reason(reason)))
    } else {
        (
            State::Unavailable,
            Some(CatalogueOverrideAdmissionReason::ProbeFailed),
        )
    };
    CatalogueOverrideAdmission {
        state,
        reason: if reviewer { reason } else { None },
        read_at: check.accepted_at,
        expires_at: check.valid_until,
    }
}

fn admission_reason(reason: &str) -> CatalogueOverrideAdmissionReason {
    use CatalogueOverrideAdmissionReason as Reason;
    match reason {
        "unsupported_machine" => Reason::UnsupportedMachine,
        "stale_report" => Reason::StaleReport,
        "check_expired" => Reason::CheckExpired,
        "policy_changed" => Reason::PolicyChanged,
        "management_disabled" => Reason::ManagementDisabled,
        "network_grant_required" => Reason::NetworkGrantRequired,
        "host_port_in_use" => Reason::HostPortInUse,
        "project_exists" => Reason::ProjectExists,
        "capacity" => Reason::Capacity,
        "inventory_incomplete" => Reason::InventoryIncomplete,
        _ => Reason::ProbeFailed,
    }
}

fn outcome(reason: &str, reviewer: bool) -> CatalogueOverrideOutcome {
    use CatalogueOverrideOutcome as Outcome;
    if reviewer {
        match reason {
            "check_expired" => Outcome::CheckExpired,
            "policy_changed" => Outcome::PolicyChanged,
            "host_port_in_use" => Outcome::HostPortInUse,
            "project_exists" => Outcome::ProjectExists,
            "file_mismatch" => Outcome::FileMismatch,
            "engine_start_refused" => Outcome::EngineStartRefused,
            "outcome_unconfirmed" => Outcome::OutcomeUnconfirmed,
            _ => Outcome::ApplyFailed,
        }
    } else if reason == "outcome_unconfirmed" || reason == "orphan" {
        Outcome::OutcomeUnconfirmed
    } else {
        Outcome::ApplyFailed
    }
}
