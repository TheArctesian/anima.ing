//! A node's long poll for the reads of its sessions, and its answer to one (THR-288, K8 Section
//! 13.2). The content passes through the hub's book of reads to the read that asked: no table,
//! no event and no log line holds it (LOG-007), and a refusal never echoes the body.

use std::time::Duration;

use axum::{
    Extension, Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use daemon_core::wire::{
    MAX_SESSION_CONTENT, RefusalCode, SessionContent, SessionReads, SessionReadsPoll,
};
use tokio::time::Instant;
use uuid::Uuid;

use super::super::{
    admission::Stop,
    credential,
    refusals::{self, Route},
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
};
use crate::{
    fleet::{
        agent_threads::sessions::{Delivery, Reads},
        events::ClientAddr,
    },
    ids::DeviceId,
};

/// How long the hub holds a poll with no read for the node (K8 Section 13.2).
const HELD: Duration = Duration::from_secs(25);
/// The largest body of a poll (K8 Section 1).
const MAX_POLL: usize = 4096;

/// The two routes of K8 Section 13.2. The book of reads comes as an extension that the hub's
/// router layers on, the same value the schema holds.
pub(in crate::fleet::metrics::ingest) fn routes() -> Router<DaemonState> {
    Router::new()
        .route("/daemon/v1/sessions/reads", post(reads))
        .route("/daemon/v1/sessions/content", post(content))
}

/// `POST /daemon/v1/sessions/reads`: 200 with the reads that wait for the node, or 204 when none
/// came within 25 seconds. Not wrapped in the ten-second answer deadline: it is a long poll.
async fn reads(
    State(state): State<DaemonState>,
    Extension(book): Extension<Reads>,
    request: Request,
) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    match held(&state, &book, request).await {
        Ok(answer) => answer,
        Err(stop) => {
            state
                .stopped(stop, (Route::SessionReads, client), now)
                .await
        }
    }
}

/// `POST /daemon/v1/sessions/content`: 204 when the hub took the content or no read waits for
/// it; 400 `MALFORMED` when it breaks K8 Section 13.2, and the read then ends as unavailable.
async fn content(
    State(state): State<DaemonState>,
    Extension(book): Extension<Reads>,
    request: Request,
) -> Response {
    within(state.deadlines.answer, async {
        let Some(client) = client_of(&request) else {
            return unmounted();
        };
        let now = state.clock.now();
        match deliver(&state, &book, request).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(stop) => {
                state
                    .stopped(stop, (Route::SessionContent, client), now)
                    .await
            }
        }
    })
    .await
}

async fn held(state: &DaemonState, book: &Reads, request: Request) -> Result<Response, Stop> {
    let (device, headers, body) = node(state, request).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, &headers, body, MAX_POLL)
        .await
        .map_err(refused)?;
    let poll: SessionReadsPoll =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    if poll.device != Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    let Some(open) = book.poll(device, Instant::now()) else {
        return Ok(busy());
    };
    let wait = async {
        loop {
            let reads = book.offer(device);
            if !reads.is_empty() {
                return reads;
            }
            // `notify_one` keeps a permit when no poll waits, so a read asked between the offer
            // and this wait still rings.
            open.bell.notified().await;
        }
    };
    let answer = match tokio::time::timeout(HELD, wait).await {
        Ok(reads) => refusals::json(StatusCode::OK, &SessionReads { reads }),
        Err(_) => StatusCode::NO_CONTENT.into_response(),
    };
    drop(open);
    Ok(answer)
}

async fn deliver(state: &DaemonState, book: &Reads, request: Request) -> Result<(), Stop> {
    let (device, headers, body) = node(state, request).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, &headers, body, MAX_SESSION_CONTENT)
        .await
        .map_err(refused)?;
    let content: SessionContent =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    drop(body);
    if content.device != Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    match book.deliver(device, content) {
        Delivery::Taken | Delivery::Unasked => Ok(()),
        Delivery::Broken => Err(refused(RefusalCode::Malformed)),
    }
}

/// The device whose daemon token the request presents, while the device takes its metrics from
/// the daemon. Holds the address and request turns only while it looks; never the device turn,
/// which a push needs while a poll is held.
pub(super) async fn node(
    state: &DaemonState,
    request: Request,
) -> Result<(DeviceId, HeaderMap, Body), Stop> {
    let client: ClientAddr = client_of(&request).ok_or(Stop::Busy)?;
    let address = state.turns.address(client.0).ok_or(Stop::Busy)?;
    let (parts, body) = request.into_parts();
    let token =
        credential::bearer(&parts.headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    let device = {
        let _request = state.turns.request().await.ok_or(Stop::Busy)?;
        let device = credential::authenticate(&state.db, &token, state.clock.now())
            .await
            .map_err(Stop::Failed)?
            .ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
        credential::daemon_name(&state.db, device)
            .await
            .map_err(Stop::Failed)?
            .ok_or(Stop::Refused(RefusalCode::TokenRefused, Some(device)))?;
        device
    };
    drop(address);
    Ok((device, parts.headers, body))
}
