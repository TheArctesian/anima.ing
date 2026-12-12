//! Keep credential minting outside the device and database turns.
use std::{net::IpAddr, time::Duration};

use axum::{body::Body, http::HeaderMap, response::Response};
use chrono::{DateTime, Utc};
use daemon_core::wire::{DaemonToken, REPOSITORY_TOKEN, RefusalCode, SecretRequest};

use super::super::{
    Error,
    admission::{Admitted, Stop, admit},
    credential, device_key,
    routes::DaemonState,
    turns::Turn,
};
use super::{
    Asked, SECRET, SECRET_LIMIT, Signed, asked, failed, secret_response, workspace_secret,
};
use crate::{
    fleet::events::ClientAddr,
    ids::DeviceId,
    work::{checkout, jobs},
};

pub(super) async fn serve(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    (address, client, issuer): (Turn<IpAddr>, ClientAddr, Option<checkout::Issuer>),
    now: DateTime<Utc>,
) -> Result<Response, Stop> {
    let asked: Asked<SecretRequest> =
        asked(state, (headers, body), address, (SECRET, SECRET_LIMIT, now)).await?;
    if asked.signed == Signed::NoKey {
        return Err(refused(asked.device));
    }
    if asked.body.purpose != REPOSITORY_TOKEN {
        return application_file(state, client, &asked).await;
    }
    let issuer = issuer.ok_or_else(|| refused(asked.device))?;
    let credential = credential::bearer(headers).ok_or_else(|| refused(asked.device))?;
    let ticket = {
        let _request = state.turns.request().await.ok_or(Stop::Busy)?;
        issuer
            .start(asked.device, &asked.body)
            .await
            .map_err(failed)?
            .ok_or_else(|| refused(asked.device))?
    };
    let device = asked.device;
    drop(asked);
    let state = state.clone();
    // A lost HTTP reply still consumes the attempt's single credential release.
    tokio::spawn(issue(state, issuer, (credential, device, client), ticket))
        .await
        .map_err(|_| Stop::Busy)?
}

async fn application_file(
    state: &DaemonState,
    client: ClientAddr,
    asked: &Asked<SecretRequest>,
) -> Result<Response, Stop> {
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let mut tx = state.db.begin().await.map_err(database)?;
    // Lock the current K8 source/token before the private job and its one-use files.
    let enrollment = if jobs::catalogue_file_requires_enrollment(&mut tx, asked.device, &asked.body)
        .await
        .map_err(failed)?
    {
        let end = workspace_secret::enrolled_until(
            &mut tx,
            asked.device,
            &asked.token,
            state.clock.now(),
        )
        .await?
        .ok_or(Stop::Refused(RefusalCode::TokenRefused, Some(asked.device)))?;
        Some(end)
    } else {
        None
    };
    let file = jobs::take_application_file(
        &mut tx,
        (&state.vault, state.clock.as_ref()),
        (asked.device, client, enrollment),
        &asked.body,
    )
    .await
    .map_err(failed)?
    .ok_or_else(|| refused(asked.device))?;
    if state.clock.now() >= file.expires_at {
        tx.rollback().await.map_err(database)?;
        return Err(refused(asked.device));
    }
    tx.commit().await.map_err(database)?;
    Ok(secret_response::answer(&file.value, file.expires_at))
}

async fn issue(
    state: DaemonState,
    issuer: checkout::Issuer,
    (credential, device, client): (DaemonToken, DeviceId, ClientAddr),
    ticket: checkout::Ticket,
) -> Result<Response, Stop> {
    let token = issuer.mint(&ticket).await.map_err(|_| refused(device))?;
    let authorization = match readmit(&state, &credential, (device, client)).await {
        Ok(admitted) => still_keyed(&state, device).await.map(|()| admitted),
        refused => refused,
    };
    let database_turn = state.turns.request().await;
    let can_release = authorization.is_ok() && database_turn.is_some();
    let result = issuer
        .finish(ticket, &token, can_release.then_some(client))
        .await;
    drop(database_turn);
    let auth_refusal = authorization.err();
    // A failed commit may be ambiguous. Try revocation while returning only the refusal.
    if result.is_err() {
        issuer.revoke_unrecorded(&token).await;
    }
    let expiry = result.map_err(failed)?;
    if let Some(stop) = auth_refusal {
        return Err(stop);
    }
    expiry
        .map(|time| secret_response::answer(&token.value, time))
        .ok_or_else(|| refused(device))
}

pub(super) async fn readmit(
    state: &DaemonState,
    credential: &DaemonToken,
    (device, client): (DeviceId, ClientAddr),
) -> Result<Admitted, Stop> {
    let admitted = tokio::time::timeout(state.deadlines.request, async {
        loop {
            if let Some(address) = state.turns.address(client.0) {
                match admit(state, credential, address, state.clock.now()).await {
                    Err(Stop::Busy) => {}
                    result => return result,
                }
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .map_err(|_| Stop::Busy)??;
    if admitted.device != device {
        return Err(Stop::Refused(RefusalCode::TokenRefused, None));
    }
    Ok(admitted)
}

/// A key removed while the credential was made releases nothing (K10 Section 15.8).
async fn still_keyed(state: &DaemonState, device: DeviceId) -> Result<(), Stop> {
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let confirmed = device_key::store::confirmed(&state.db, device)
        .await
        .map_err(|error| Stop::Failed(error.into()))?;
    confirmed.map(|_| ()).ok_or_else(|| refused(device))
}

pub(super) fn refused(device: DeviceId) -> Stop {
    Stop::Refused(RefusalCode::SecretRefused, Some(device))
}

fn database(error: sqlx::Error) -> Stop {
    Stop::Failed(Error::Database(error))
}
