//! Signed reports and private dispatch before ordinary work handling.
use std::net::IpAddr;

use axum::{
    body::Body,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use chrono::{DateTime, Utc};
use daemon_core::wire::{RefusalCode, WorkReport};
use serde::Deserialize;

#[cfg(unix)]
use crate::ids::DeviceId;
use crate::{
    fleet::events::{ClientAddr, Operator},
    work::jobs::{self, Reporting},
};

use super::{
    ArtifactStore, Asked, DaemonState, REPORT, REPORT_LIMIT, Signed, Stop, Turn, asked, failed,
    follow, refusals, remote_threads, threads,
};

pub(super) async fn reported(
    state: &DaemonState,
    request: (&HeaderMap, Body),
    (address, client, artifacts, note, follow): (
        Turn<IpAddr>,
        ClientAddr,
        Option<ArtifactStore>,
        Option<jobs::ReportNote>,
        Option<jobs::FollowRegistry>,
    ),
    now: DateTime<Utc>,
) -> Result<Response, Stop> {
    let mut asked: Asked<serde_json::Value> =
        asked(state, request, address, (REPORT, REPORT_LIMIT, now)).await?;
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
    let private = follow::from_verified_body(&asked.raw, &mut asked.body);
    if let Some(response) = follow::receive(
        state,
        &holder,
        (&asked.body, private),
        (follow, asked.signer.as_ref(), client),
    )
    .await?
    {
        return Ok(response);
    }
    match threads::report(state, &holder, &asked.body, (Operator::hub(), client)).await {
        Ok(Some(response)) => return Ok(response),
        Ok(None) => {}
        Err(error) => return Ok(remote_threads::response(&error)),
    }
    ordinary(
        state,
        &holder,
        (&asked.body, &asked.body_digest),
        (artifacts, note, client, now),
    )
    .await
}

async fn ordinary(
    state: &DaemonState,
    holder: &remote_threads::Holder,
    (body, digest): (&serde_json::Value, &[u8; 32]),
    (artifacts, note, client, now): (
        Option<ArtifactStore>,
        Option<jobs::ReportNote>,
        ClientAddr,
        DateTime<Utc>,
    ),
) -> Result<Response, Stop> {
    let device = holder.device;
    let refused = |code| Stop::Refused(code, Some(device));
    let report = WorkReport::deserialize(body).map_err(|_| refused(RefusalCode::Malformed))?;
    #[cfg(unix)]
    let retained = artifact_retained(artifacts.as_ref(), device, &report).await;
    #[cfg(not(unix))]
    let retained = {
        let _ = artifacts;
        false
    };
    let (mut tx, _) = match holder.locked(state).await {
        Ok(locked) => locked,
        Err(error) => return Ok(remote_threads::response(&error)),
    };
    let answer = jobs::report_in(
        &mut tx,
        &state.bus,
        (device, &report, retained, Some(digest)),
        (client, state.clock.now()),
    )
    .await
    .map_err(failed)?;
    if let (Reporting::Reported(_), Some(note)) = (&answer, note) {
        note(&mut tx, device, body, now).await.map_err(failed)?;
    }
    tx.commit().await.map_err(|error| failed(error.into()))?;
    match answer {
        Reporting::Reported(answer) => Ok(refusals::json(StatusCode::OK, &answer)),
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
