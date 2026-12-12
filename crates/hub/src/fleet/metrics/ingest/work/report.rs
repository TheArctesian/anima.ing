//! Signed reports and private dispatch before ordinary work handling.
mod source;

use std::net::IpAddr;

use axum::{
    body::Body,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use chrono::{DateTime, Utc};
use daemon_core::{
    device_key::KeyId,
    wire::{RefusalCode, WorkReport, application_configuration::Projection},
};
use serde::Deserialize;

#[cfg(unix)]
use crate::ids::DeviceId;
use crate::{
    fleet::events::{ClientAddr, Operator},
    work::jobs::{self, Reporting},
};

use super::{
    ArtifactStore, Asked, DaemonState, REPORT, REPORT_LIMIT, Signed, Stop, Turn, asked,
    configuration, failed, follow, refusals, remote_threads, threads,
};

struct SignedReport<'a> {
    raw: &'a [u8],
    stripped: &'a serde_json::Value,
    digest: &'a [u8; 32],
    signer: Option<&'a KeyId>,
    projection: Option<&'a Projection>,
}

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
    let (projection, private) = isolate(
        (&asked.raw, &mut asked.body, asked.signer.as_ref()),
        (state, &holder),
        (follow, client),
    )
    .await?;
    if let Some(response) = private {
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
        SignedReport {
            raw: &asked.raw,
            stripped: &asked.body,
            digest: &asked.body_digest,
            signer: asked.signer.as_ref(),
            projection: projection.as_ref(),
        },
        (artifacts, note, client, now),
    )
    .await
}

async fn isolate(
    (raw, body, signer): (&[u8], &mut serde_json::Value, Option<&KeyId>),
    (state, holder): (&DaemonState, &remote_threads::Holder),
    (follow, client): (Option<jobs::FollowRegistry>, ClientAddr),
) -> Result<(Option<Projection>, Option<Response>), Stop> {
    let configuration_member = body.get("applicationConfiguration").is_some();
    if configuration_member && body.get("containerFollowV1").is_some() {
        return Err(Stop::Refused(RefusalCode::Malformed, Some(holder.device)));
    }
    let projection = configuration::extract(raw, body);
    let private = follow::from_verified_body(raw, body);
    let answer = follow::receive(
        state,
        holder,
        (body, private, configuration_member),
        (follow, signer, client),
    )
    .await?;
    Ok((projection, answer))
}

async fn ordinary(
    state: &DaemonState,
    holder: &remote_threads::Holder,
    SignedReport {
        raw,
        stripped,
        digest,
        signer,
        projection,
    }: SignedReport<'_>,
    (artifacts, note, client, now): (
        Option<ArtifactStore>,
        Option<jobs::ReportNote>,
        ClientAddr,
        DateTime<Utc>,
    ),
) -> Result<Response, Stop> {
    let device = holder.device;
    let refused = |code| Stop::Refused(code, Some(device));
    let report = WorkReport::deserialize(stripped).map_err(|_| refused(RefusalCode::Malformed))?;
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
    let configuration = configuration::confirmed(
        &mut tx,
        device,
        (signer, projection),
        (&holder.token, state.clock.now()),
    )
    .await
    .map_err(|error| failed(error.into()))?;
    let mut source_confirmation =
        source::confirmed(state, &mut tx, holder, (signer, raw, &report)).await?;
    let answer = jobs::report_in(
        &mut tx,
        &state.bus,
        (
            device,
            &report,
            retained,
            jobs::ReportEvidence {
                digest: Some(digest),
                configuration,
                source_confirmation: source_confirmation.as_mut(),
            },
        ),
        (client, state.clock.now()),
    )
    .await
    .map_err(failed)?;
    if let (Reporting::Reported(_), Some(note)) = (&answer, note) {
        note(&mut tx, device, stripped, now).await.map_err(failed)?;
    }
    if let Some(proof) = source_confirmation {
        jobs::settle_repository_source(&mut tx, device, proof, state.clock.as_ref())
            .await
            .map_err(|error| failed(error.into()))?;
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
