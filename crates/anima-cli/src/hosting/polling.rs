//! Read-only receipt polling shared by Catalogue and the scoped Routes workflows.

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
    let watch = watch_receipts(|| status(hub, id), terminal, limit, None).await?;
    let install = install_progress(hub, &watch.request).await;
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
    let state = apply.as_ref().and_then(|apply| {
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
    });
    let observed_health = apply.as_ref().and_then(|apply| {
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
        observation: if apply.is_some() {
            Observation::Observed
        } else {
            Observation::Unavailable
        },
        state,
        failure,
        observed_health,
    })
}

fn terminal(request: &Status) -> bool {
    use hosting_status::{HostingRequestState, WorkJobState};
    match request.state {
        HostingRequestState::PENDING_REVIEW => false,
        HostingRequestState::QUEUED => matches!(
            request.job_state,
            Some(WorkJobState::DONE | WorkJobState::FAILED | WorkJobState::STOPPED)
        ),
        _ => true,
    }
}
