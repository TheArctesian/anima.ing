//! `POST /daemon/v1/screen-sharing/vnc` and the `screenSharing` member of a push (K8 Section 11;
//! LVS-005, LVS-006, R-483). The daemon token is the credential; checks run in the order of
//! the key fetch (Section 9): bearer, size, JSON, device; then a request that is not the open one
//! is `409 STALE`. The body and the password are wiped on drop and never logged (LOG-007).

#[cfg(test)]
mod tests;

use std::net::IpAddr;

use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse as _, Response},
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::device_key::Subject;
use daemon_core::wire::{RefusalCode, ScreenSharingAsk, VncReport};

use super::{
    Error,
    admission::{Admitted, Stop, admit},
    credential, device_key,
    refusals::Route,
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    turns::Turn,
};
use crate::{
    fleet::{
        devices::{self, ScreenSharingReported},
        events::{ClientAddr, Operator, Trail},
    },
    ids::DeviceId,
};

const BODY_LIMIT: usize = 4 * 1024;

const PATH: &str = "/daemon/v1/screen-sharing/vnc";

pub(super) fn routes() -> Router<DaemonState> {
    Router::new().route(PATH, post(report))
}

async fn report(State(state): State<DaemonState>, request: Request) -> Response {
    within(state.deadlines.answer, serve_report(state, request)).await
}

/// `204` once the report is stored; a refusal goes to the event log without the token.
async fn serve_report(state: DaemonState, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    match reported(&state, (&parts.headers, body), (address, client), now).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(stop) => {
            let route = (Route::ScreenSharingReport, client);
            state.stopped(stop, route, now).await
        }
    }
}

async fn reported(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    (address, client): (Turn<IpAddr>, ClientAddr),
    now: DateTime<Utc>,
) -> Result<(), Stop> {
    let token =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    let Admitted {
        device,
        turn: _turn,
        ..
    } = admit(state, &token, address, now).await?;
    drop(token);
    let refused = |code| Stop::Refused(code, Some(device));
    let report = {
        let body = read_body(state, headers, body, BODY_LIMIT)
            .await
            .map_err(refused)?;
        device_key::required(state, (headers, Subject::Body(&body)), (device, PATH), now).await?;
        serde_json::from_slice::<VncReport>(&body).map_err(|_| refused(RefusalCode::Malformed))?
    };
    if DeviceId::from(report.device) != device {
        return Err(refused(RefusalCode::WrongDevice));
    }
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let trail = Trail::new(&state.bus, (Operator::hub(), client), now);
    let outcome = devices::report_screen_sharing(&state.db, &state.vault, (device, report), trail)
        .await
        .map_err(|error| Stop::Failed(Error::from(error)))?;
    match outcome {
        ScreenSharingReported::Taken => Ok(()),
        ScreenSharingReported::Malformed => Err(refused(RefusalCode::Malformed)),
        ScreenSharingReported::Stale => Err(refused(RefusalCode::Stale)),
    }
}

/// `None` when the device has no pending setup or it cannot be read: the batch stays stored, and
/// the next push asks again.
pub(super) async fn asked(state: &DaemonState, device: DeviceId) -> Option<ScreenSharingAsk> {
    match devices::screen_sharing_asked(&state.db, device).await {
        Ok(request) => request.map(|set_up| ScreenSharingAsk { set_up }),
        Err(error) => {
            tracing::error!(%error, "the screen-sharing setup of a daemon could not be read");
            None
        }
    }
}
