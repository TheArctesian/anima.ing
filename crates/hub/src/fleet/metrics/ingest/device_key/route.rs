//! `POST /daemon/v1/device-key` (K8 Section 12; K10 Section 15.4): a device that enrolled before
//! task W7, or that lost its key, gives a key with its token. The route takes the token alone,
//! also from a device with a `confirmed` key (R-NEW-w7loss): a daemon that lost its key cannot
//! sign. Such a key waits for the operator, who compares its identifier.

use std::net::IpAddr;

use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::device_key::Proof;
use daemon_core::wire::{DeviceKeyRequest, DeviceKeyState, KeyOffer, KeyState, RefusalCode};

use super::super::{
    admission::{Admitted, Stop, admit},
    credential,
    refusals::{self, Route},
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    turns::Turn,
};
use super::store;
use crate::fleet::events::{self, ActorKind, ClientAddr, NewEvent, Severity, Source};

pub(in crate::fleet::metrics::ingest) const PATH: &str = "/daemon/v1/device-key";

/// A key and its proof are under 400 bytes of JSON.
const BODY_LIMIT: usize = 4 * 1024;

pub(in crate::fleet::metrics::ingest) fn routes() -> Router<DaemonState> {
    Router::new().route(PATH, post(device_key))
}

async fn device_key(State(state): State<DaemonState>, request: Request) -> Response {
    let limit = state.deadlines.answer;
    within(limit, serve(state, request)).await
}

async fn serve(state: DaemonState, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    match added(&state, (&parts.headers, body), (address, client), now).await {
        Ok(answer) => refusals::json(StatusCode::OK, &answer),
        Err(stop) => state.stopped(stop, (Route::DeviceKey, client), now).await,
    }
}

async fn added(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    (address, client): (Turn<IpAddr>, ClientAddr),
    now: DateTime<Utc>,
) -> Result<DeviceKeyState, Stop> {
    let token =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    let Admitted {
        device,
        name,
        turn: _turn,
    } = admit(state, &token, address, now).await?;
    drop(token);
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, headers, body, BODY_LIMIT)
        .await
        .map_err(refused)?;
    let asked = serde_json::from_slice::<DeviceKeyRequest>(&body)
        .map_err(|_| refused(RefusalCode::Malformed))?;
    if asked.device != uuid::Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    let failed = |error: sqlx::Error| Stop::Failed(error.into());
    let (hub, _) = store::identity(&state.db).await.map_err(failed)?;
    let proof = Proof::Add {
        device: device.into(),
        hub,
    };
    if !asked.key.proves(&proof) {
        return Err(refused(RefusalCode::SignatureRefused));
    }
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let mut tx = state.db.begin().await.map_err(failed)?;
    let added = store::add(&mut tx, device, &asked.key, (Some(client.0), now))
        .await
        .map_err(failed)?;
    let told = told(added, &asked.key, &name);
    let (answer, message) = told.ok_or_else(|| refused(RefusalCode::SignatureRefused))?;
    if let Some((severity, message)) = message {
        let event = NewEvent {
            severity,
            source: Source::Metrics,
            device: Some((device, name)),
            message,
            actor: ActorKind::Hub,
        };
        events::record(&mut tx, &state.bus, now, event)
            .await
            .map_err(|error| Stop::Failed(error.into()))?;
    }
    tx.commit().await.map_err(failed)?;
    Ok(DeviceKeyState { hub, state: answer })
}

/// The answer of an added key and the event that tells a person of it; `None` when the key is
/// refused.
fn told(
    added: store::Added,
    offer: &KeyOffer,
    name: &str,
) -> Option<(KeyState, Option<(Severity, String)>)> {
    let key = offer.public.id();
    Some(match added {
        store::Added::Refused => return None,
        store::Added::Confirmed => (KeyState::Confirmed, None),
        store::Added::StillWaiting => (KeyState::Waiting, None),
        store::Added::FirstUse => (
            KeyState::Confirmed,
            Some((
                Severity::Info,
                format!("Accepted the first device key {key} of {name} on first use."),
            )),
        ),
        store::Added::Waiting { replaced } => (
            KeyState::Waiting,
            Some((
                Severity::Warning,
                format!(
                    "A new device key for {name} waits for you: {key}, said by the machine to be \
                     of kind {}{}.",
                    offer.kind.as_str(),
                    if replaced {
                        "; it replaces the key that waited before"
                    } else {
                        ""
                    }
                ),
            )),
        ),
    })
}
