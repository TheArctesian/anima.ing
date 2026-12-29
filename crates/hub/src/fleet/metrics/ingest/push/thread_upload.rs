//! Transcript uploads use the daemon credential and its turn without marking metrics fresh.

use std::net::IpAddr;

use axum::{
    Extension,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use chrono::{DateTime, Utc};
use daemon_core::device_key::Subject;
use daemon_core::wire::{MAX_THREAD_UPLOAD, RefusalCode, ThreadUpload, ThreadUploadReceipt};
use uuid::Uuid;

use super::super::{
    Error,
    admission::{Admitted, Stop, admit},
    credential, device_key,
    refusals::{self, Route},
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    store,
    turns::Turn,
};
use crate::fleet::{
    agent_threads::{self, Arrivals},
    devices::{self, MetricsSource},
};

pub(in crate::fleet::metrics::ingest) const PATH: &str = "/daemon/v1/threads/entries";

pub(in crate::fleet::metrics::ingest) async fn serve(
    State(state): State<DaemonState>,
    Extension(arrivals): Extension<Arrivals>,
    request: Request,
) -> Response {
    within(state.deadlines.answer, receive(state, arrivals, request)).await
}

async fn receive(state: DaemonState, arrivals: Arrivals, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    match upload(&state, (&parts.headers, body), address, now).await {
        Ok(receipt) => {
            arrivals.publish(receipt.id);
            refusals::json(StatusCode::OK, &receipt)
        }
        Err(stop) => {
            state
                .stopped(stop, (Route::ThreadUpload, client), now)
                .await
        }
    }
}

async fn upload(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    address: Turn<IpAddr>,
    now: DateTime<Utc>,
) -> Result<ThreadUploadReceipt, Stop> {
    let token =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    let Admitted {
        device,
        turn: _turn,
        ..
    } = admit(state, &token, address, now).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, headers, body, MAX_THREAD_UPLOAD)
        .await
        .map_err(refused)?;
    device_key::required(state, (headers, Subject::Body(&body)), (device, PATH), now).await?;
    let request: ThreadUpload =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    if request.device != Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    if !request.fits() {
        return Err(refused(RefusalCode::Malformed));
    }
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let mut tx = state.db.begin().await.map_err(failed)?;
    match devices::lock_metrics_source(&mut tx, device).await {
        Ok(MetricsSource::Daemon) => (),
        Ok(_) | Err(devices::Error::NotFound(_)) => return Err(refused(RefusalCode::TokenRefused)),
        Err(error) => return Err(Stop::Failed(Error::Devices(error))),
    }
    if !store::lock_token(&mut tx, device, token.hash(), now)
        .await
        .map_err(failed)?
    {
        return Err(refused(RefusalCode::TokenRefused));
    }
    let receipt = agent_threads::append(&mut tx, device, &request, now)
        .await
        .map_err(failed)?
        .ok_or_else(|| refused(RefusalCode::Malformed))?;
    tx.commit().await.map_err(failed)?;
    Ok(receipt)
}

fn failed(error: sqlx::Error) -> Stop {
    Stop::Failed(Error::Database(error))
}
