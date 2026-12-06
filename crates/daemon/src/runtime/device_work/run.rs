//! Check the current attempt before touching a simulator and renew only that attempt.

use std::{sync::Arc, time::Duration};

use daemon_core::wire::{
    DeviceFailure, DeviceParameters, DeviceReport, DeviceScope, DeviceStage, RefusalCode,
    WorkReport, WorkState, WorkType,
};
use tokio::sync::{Mutex, watch};
use tokio::time::Instant;

use super::{
    HubTarget,
    journal::{Completed, Journal, Work},
    platforms::Adapters,
};
use crate::hub::answer::Answer;

const HEARTBEAT: Duration = Duration::from_secs(12);
const WORK_LEASE: Duration = Duration::from_secs(90);

pub(super) enum Next {
    Replay(Work),
    Complete,
}

enum Authority {
    Granted(Instant),
    Ended,
    Unknown,
}

pub(super) async fn deliver(
    store: Arc<Mutex<Adapters>>,
    journal: Journal,
    target: HubTarget,
    mut work: Work,
) -> Next {
    if let Some(complete) = &work.complete {
        if journal.save(Some(&work)).is_err() {
            return Next::Replay(work);
        }
        let receipt = report(&work, complete.state, complete.device.clone());
        return acknowledged(&journal, &target, &receipt)
            .await
            .map_or(Next::Replay(work), |()| Next::Complete);
    }
    let Some(parameters) = work.parameters() else {
        return Next::Replay(work);
    };
    let scope = parameters.scope();
    let (stage_tx, stage_rx) = watch::channel(match parameters {
        DeviceParameters::Prepare(_) => DeviceStage::Provisioning,
        DeviceParameters::Reclaim(_) => DeviceStage::Reclaiming,
    });
    let first_stage = *stage_rx.borrow();
    let mut until = match progress(&target, &work, scope, first_stage).await {
        Authority::Granted(until) => until,
        Authority::Ended => return forget(&journal, work),
        Authority::Unknown => return Next::Replay(work),
    };

    let operation = async { store.lock().await.execute(parameters, stage_tx).await };
    tokio::pin!(operation);
    let result = loop {
        let Some(remaining) = until.checked_duration_since(Instant::now()) else {
            return Next::Replay(work);
        };
        tokio::select! {
            biased;
            () = tokio::time::sleep_until(until) => return Next::Replay(work),
            result = &mut operation => break result,
            () = tokio::time::sleep(HEARTBEAT.min(remaining / 2)) => {
                let stage = *stage_rx.borrow();
                match tokio::time::timeout(remaining, progress(&target, &work, scope, stage)).await {
                    Ok(Authority::Granted(renewed)) => until = renewed,
                    Ok(Authority::Ended) => return forget(&journal, work),
                    Ok(Authority::Unknown) | Err(_) => return Next::Replay(work),
                }
            }
        }
    };

    let completed = terminal(work.kind, scope, result);
    let receipt = report(&work, completed.state, completed.device.clone());
    work.complete = Some(completed);
    if journal.save(Some(&work)).is_err() {
        return Next::Replay(work);
    }
    acknowledged(&journal, &target, &receipt)
        .await
        .map_or(Next::Replay(work), |()| Next::Complete)
}

async fn progress(
    target: &HubTarget,
    work: &Work,
    scope: DeviceScope,
    stage: DeviceStage,
) -> Authority {
    let receipt = report(
        work,
        WorkState::Running,
        DeviceReport::Progress {
            lease: scope.lease,
            generation: scope.generation,
            stage,
            estimate_seconds: None,
        },
    );
    let started = Instant::now();
    match send(target, &receipt).await {
        Some(Answer::Accepted(receipt)) if receipt.receipt.stop.is_none() => {
            permit_deadline(started, Instant::now(), receipt.permit_ms)
                .map_or(Authority::Unknown, Authority::Granted)
        }
        Some(
            Answer::Accepted(_) | Answer::Refused(RefusalCode::NotHolder | RefusalCode::WorkOff),
        ) => Authority::Ended,
        _ => Authority::Unknown,
    }
}

fn permit_deadline(started: Instant, received: Instant, permit_ms: Option<u32>) -> Option<Instant> {
    let permit = Duration::from_millis(u64::from(permit_ms?));
    if permit.is_zero() || permit > WORK_LEASE {
        return None;
    }
    started
        .checked_add(permit)
        .filter(|deadline| *deadline > received)
}

fn forget(journal: &Journal, work: Work) -> Next {
    if journal.save(None).is_ok() {
        Next::Complete
    } else {
        Next::Replay(work)
    }
}

async fn acknowledged(journal: &Journal, target: &HubTarget, receipt: &WorkReport) -> Option<()> {
    if matches!(
        send(target, receipt).await,
        Some(Answer::Accepted(_) | Answer::Refused(RefusalCode::NotHolder | RefusalCode::WorkOff))
    ) {
        journal.save(None).ok()
    } else {
        None
    }
}

async fn send(
    target: &HubTarget,
    receipt: &WorkReport,
) -> Option<Answer<daemon_core::wire::DeviceReported>> {
    let credentials = super::credential(target).await?;
    let body = serde_json::to_value(receipt).ok()?;
    Some(
        target
            .hub
            .report_device_work(&credentials.token, &body)
            .await,
    )
}

fn terminal(kind: WorkType, scope: DeviceScope, result: Result<(), DeviceFailure>) -> Completed {
    let DeviceScope { lease, generation } = scope;
    let (state, typed) = match result {
        Ok(()) if kind == WorkType::DevicePrepare => {
            (WorkState::Done, DeviceReport::Ready { lease, generation })
        }
        Ok(()) => (WorkState::Done, DeviceReport::Clean { lease, generation }),
        Err(reason) => (
            WorkState::Failed,
            DeviceReport::Failed {
                lease,
                generation,
                reason,
            },
        ),
    };
    Completed {
        state,
        device: typed,
    }
}

const fn report(work: &Work, state: WorkState, device: DeviceReport) -> WorkReport {
    WorkReport {
        id: work.id,
        attempt: work.attempt,
        state,
        log: None,
        result: None,
        progress: None,
        device: Some(device),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn th133_device_authority_is_relative_to_request_send_and_fails_closed() {
        let sent = Instant::now();
        let received = sent + Duration::from_secs(2);
        assert_eq!(
            permit_deadline(sent, received, Some(3000)),
            Some(sent + Duration::from_secs(3))
        );
        for invalid in [None, Some(0), Some(2000), Some(90_001)] {
            assert!(permit_deadline(sent, received, invalid).is_none());
        }
    }
}
