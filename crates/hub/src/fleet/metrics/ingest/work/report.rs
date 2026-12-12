//! The signed work report and the private H89 proof.

use axum::{
    body::Body,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use chrono::{DateTime, Utc};
use daemon_core::wire::{RefusalCode, WorkReport};
use serde::Deserialize;

use crate::{
    fleet::events::{ClientAddr, Operator},
    ids::DeviceId,
    work::jobs::{self, Reporting},
};

use super::{
    ArtifactStore, Asked, DaemonState, REPORT, REPORT_LIMIT, Signed, Stop, Turn, asked,
    configuration, failed, refusals, remote_threads, threads,
};
use std::net::IpAddr;

pub(super) async fn reported(
    state: &DaemonState,
    request: (&HeaderMap, Body),
    (address, client, artifacts, note): (
        Turn<IpAddr>,
        ClientAddr,
        Option<ArtifactStore>,
        Option<jobs::ReportNote>,
    ),
    now: DateTime<Utc>,
) -> Result<Response, Stop> {
    let mut asked: Asked<serde_json::Value> =
        asked(state, request, address, (REPORT, REPORT_LIMIT, now)).await?;
    let projection = configuration::extract(&asked.raw, &mut asked.body);
    let device = asked.device;
    let refused = |code| Stop::Refused(code, Some(device));
    if asked.signed == Signed::NoKey {
        return Err(refused(RefusalCode::NotHolder));
    }
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let holder = remote_threads::Holder {
        device,
        token: asked.token,
    };
    match threads::report(state, &holder, &asked.body, (Operator::hub(), client)).await {
        Ok(Some(response)) => return Ok(response),
        Ok(None) => {}
        Err(error) => return Ok(remote_threads::response(&error)),
    }
    let report =
        WorkReport::deserialize(&asked.body).map_err(|_| refused(RefusalCode::Malformed))?;
    let retained = artifact_retained(artifacts.as_ref(), device, &report).await;
    let (mut tx, _) = match holder.locked(state).await {
        Ok(locked) => locked,
        Err(error) => return Ok(remote_threads::response(&error)),
    };
    let configuration = configuration::confirmed(
        &mut tx,
        device,
        (asked.signing_key.as_ref(), projection.as_ref()),
        (&holder.token, state.clock.now()),
    )
    .await
    .map_err(|error| failed(error.into()))?;
    let answer = jobs::report_in(
        &mut tx,
        &state.bus,
        (
            device,
            &report,
            retained,
            jobs::ReportEvidence {
                digest: Some(&asked.body_digest),
                configuration,
            },
        ),
        (client, state.clock.now()),
    )
    .await
    .map_err(failed)?;
    if let (Reporting::Reported(_), Some(note)) = (&answer, note) {
        note(&mut tx, device, &asked.body, now)
            .await
            .map_err(failed)?;
    }
    tx.commit().await.map_err(|error| failed(error.into()))?;
    response(&answer, device)
}

fn response(answer: &Reporting, device: DeviceId) -> Result<Response, Stop> {
    let refused = |code| Stop::Refused(code, Some(device));
    match answer {
        Reporting::Reported(answer) => Ok(refusals::json(StatusCode::OK, answer)),
        Reporting::NotHolder => Err(refused(RefusalCode::NotHolder)),
        Reporting::Malformed => Err(refused(RefusalCode::Malformed)),
        Reporting::Off => Err(refused(RefusalCode::WorkOff)),
    }
}

#[cfg(unix)]
async fn artifact_retained(
    store: Option<&ArtifactStore>,
    device: DeviceId,
    report: &WorkReport,
) -> bool {
    if report.state == daemon_core::wire::WorkState::Done
        && let Some(store) = store
    {
        return store
            .confirms_retention(device.into(), report.id, report.attempt)
            .await;
    }
    false
}

#[cfg(not(unix))]
fn artifact_retained(
    _: Option<&ArtifactStore>,
    _: DeviceId,
    _: &WorkReport,
) -> std::future::Ready<bool> {
    std::future::ready(false)
}
