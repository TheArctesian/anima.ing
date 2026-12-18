//! Read-only receipt polling shared by Catalogue and the scoped Routes workflows.

pub(super) mod binding;

use std::{future::Future, time::Duration};

use serde::Serialize;
use tokio::time::Instant;

use crate::{failure::Failure, hub::Hub};

use super::{
    Status,
    documents::{HostingInstallApply, hosting_install_apply, hosting_status},
    status,
};

#[derive(Serialize)]
pub(crate) struct WatchResult<R = Status> {
    pub(crate) request: R,
    pub(super) terminal: bool,
    checks: u16,
}

#[derive(Serialize)]
pub(super) struct InstallProgress {
    operation_id: String,
    observation: Observation,
    pub(super) state: Option<&'static str>,
    pub(super) failure: Option<&'static str>,
    pub(super) observed_health: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Observation {
    Observed,
    Unavailable,
}

#[derive(Serialize)]
pub(crate) struct CatalogueWatchResult {
    #[serde(flatten)]
    pub(super) watch: WatchResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) install: Option<InstallProgress>,
}

pub(crate) async fn watch(
    hub: &Hub,
    id: &str,
    limit: u16,
) -> Result<CatalogueWatchResult, Failure> {
    let binding = binding::Binding::default();
    let mut watch = watch_receipts(
        || async { binding.check(status(hub, id).await?) },
        |row| terminal(row) || hosted_hold(row),
        limit,
        None,
    )
    .await?;
    let install = install_progress(hub, &watch.request).await;
    // An apply can finish between the last request check and its own read.
    // Keep both observations, but never ask the caller to follow an ended job.
    watch.terminal = terminal(&watch.request)
        || matches!(
            install.as_ref().and_then(|row| row.state),
            Some("done" | "failed" | "stopped")
        );
    Ok(CatalogueWatchResult { watch, install })
}

pub(crate) const DEFAULT_WATCH_CHECKS: u16 = 30;

pub(crate) async fn watch_receipts<R, Read, ReadFuture>(
    mut read: Read,
    terminal: impl Fn(&R) -> bool,
    limit: u16,
    deadline: Option<Instant>,
) -> Result<WatchResult<R>, Failure>
where
    Read: FnMut() -> ReadFuture,
    ReadFuture: Future<Output = Result<R, Failure>>,
{
    let limit = limit.clamp(1, 120);
    let mut checks = 1;
    let mut request = if let Some(deadline) = deadline {
        tokio::time::timeout_at(deadline, read())
            .await
            .map_err(|_| Failure::NotDelivered {
                message: "The Hub did not answer before the watch deadline.".to_owned(),
            })??
    } else {
        read().await?
    };
    while !terminal(&request) && checks < limit {
        let next = async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            read().await
        };
        request = if let Some(deadline) = deadline {
            match tokio::time::timeout_at(deadline, next).await {
                Ok(receipt) => receipt?,
                Err(_) => break,
            }
        } else {
            next.await?
        };
        checks += 1;
    }
    Ok(WatchResult {
        terminal: terminal(&request),
        request,
        checks,
    })
}

async fn install_progress(hub: &Hub, request: &Status) -> Option<InstallProgress> {
    let (Some(job), Some(application)) = (&request.job_id, &request.application_id) else {
        return None;
    };
    let result = hub
        .run::<HostingInstallApply>(hosting_install_apply::Variables { id: job.clone() })
        .await;
    let apply = result.ok().and_then(|data| data.application_apply);
    let apply = apply.filter(|apply| {
        apply.id == *job
            && apply.application_id == *application
            && apply.device_id == request.device_id
    });
    let state = apply
        .as_ref()
        .and_then(|apply| {
            [
                "queued",
                "claimed",
                "preparing",
                "running",
                "finishing",
                "done",
                "failed",
                "stopped",
            ]
            .into_iter()
            .find(|state| *state == apply.state)
        })
        .filter(|state| settled_state(request).is_none_or(|prior| prior == *state));
    let observed_health = apply
        .as_ref()
        .filter(|_| state.is_some())
        .and_then(|apply| {
            let health = apply.health.as_deref()?;
            ["healthy", "unhealthy", "no_check", "not_waited", "unknown"]
                .into_iter()
                .find(|value| *value == health)
        });
    let failure = match state {
        Some("failed") => Some("apply_failed"),
        Some("stopped") => Some("apply_stopped"),
        _ => None,
    };
    Some(InstallProgress {
        operation_id: job.clone(),
        observation: if state.is_some() {
            Observation::Observed
        } else {
            Observation::Unavailable
        },
        state,
        failure,
        observed_health,
    })
}

fn settled_state(request: &Status) -> Option<&'static str> {
    use hosting_status::WorkJobState;
    match request.job_state {
        Some(WorkJobState::DONE) => Some("done"),
        Some(WorkJobState::FAILED) => Some("failed"),
        Some(WorkJobState::STOPPED) => Some("stopped"),
        _ => None,
    }
}

pub(super) fn hosted_hold(request: &Status) -> bool {
    matches!(
        request.state,
        hosting_status::HostingRequestState::PENDING_REVIEW
    ) && matches!(
        request.blocker,
        Some(hosting_status::HostingReviewBlocker::HOSTED_APPROVAL_UNAVAILABLE)
    )
}

fn terminal(request: &Status) -> bool {
    matches!(request.state, hosting_status::HostingRequestState::EXPIRED)
        || settled_state(request).is_some()
}
