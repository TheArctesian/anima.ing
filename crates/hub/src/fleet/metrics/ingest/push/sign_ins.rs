//! A node's long request for the copy of a sign-in, and its copy (K8 Sections 14.3 and 14.5,
//! TH205). The bytes pass through the hub's book of copy requests to the mutation that asked: no
//! table, event or log line of these routes holds a byte, its base64, a path or a `request`
//! value (LOG-007), and a refusal never echoes the body. The body buffers are wiped on drop.

use std::time::Duration;

use axum::{
    Extension, Router,
    extract::{Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use daemon_core::wire::{
    MAX_SIGN_IN_COPY, RefusalCode, SignInCopy, SignInRequests, SignInRequestsPoll,
};
use tokio::time::Instant;
use uuid::Uuid;

use super::{
    super::{
        admission::Stop,
        refusals::{self, Route},
        routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    },
    session_reads::node,
};
use crate::fleet::bots::sign_ins::requests::{CopyRequests, Delivery};

/// How long the hub holds a request with no copy for the node (K8 Section 14.3).
const HELD: Duration = Duration::from_secs(25);
/// The largest body of a long request (K8 Section 14).
const MAX_POLL: usize = 4096;

/// The two routes of K8 Sections 14.3 and 14.5. The book comes as an extension that the hub's
/// router layers on, the same value the schema holds.
pub(in crate::fleet::metrics::ingest) fn routes() -> Router<DaemonState> {
    Router::new()
        .route("/daemon/v1/sign-ins/requests", post(requests))
        .route("/daemon/v1/sign-ins/copy", post(copy))
}

/// 204 with `Cache-Control: no-store`, as both routes answer (K8 Section 14).
fn empty() -> Response {
    (
        StatusCode::NO_CONTENT,
        [(header::CACHE_CONTROL, "no-store")],
    )
        .into_response()
}

/// `POST /daemon/v1/sign-ins/requests`: 200 with the one request that waits for the node, or 204
/// when none came within 25 seconds. Not wrapped in the ten-second answer deadline.
async fn requests(
    State(state): State<DaemonState>,
    Extension(book): Extension<CopyRequests>,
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
                .stopped(stop, (Route::SignInRequests, client), now)
                .await
        }
    }
}

/// `POST /daemon/v1/sign-ins/copy`: 204 when the hub took the copy or no request matches it; 400
/// `MALFORMED` when it breaks K8 Section 14.5, and the request that it names then ends.
async fn copy(
    State(state): State<DaemonState>,
    Extension(book): Extension<CopyRequests>,
    request: Request,
) -> Response {
    within(state.deadlines.answer, async {
        let Some(client) = client_of(&request) else {
            return unmounted();
        };
        let now = state.clock.now();
        match deliver(&state, &book, request).await {
            Ok(()) => empty(),
            Err(stop) => state.stopped(stop, (Route::SignInCopy, client), now).await,
        }
    })
    .await
}

async fn held(
    state: &DaemonState,
    book: &CopyRequests,
    request: Request,
) -> Result<Response, Stop> {
    let (device, headers, body) = node(state, request).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, &headers, body, MAX_POLL)
        .await
        .map_err(refused)?;
    let poll: SignInRequestsPoll =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    if poll.device != Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    let Some(hold) = book.hold(device, Instant::now()) else {
        return Ok(busy());
    };
    let wait = async {
        loop {
            if let Some(request) = book.offer(device, Instant::now()) {
                return request;
            }
            // `notify_one` keeps a permit when no request waits, so a copy asked between the
            // offer and this wait still rings.
            hold.bell.notified().await;
        }
    };
    let answer = match tokio::time::timeout(HELD, wait).await {
        Ok(request) => refusals::json(
            StatusCode::OK,
            &SignInRequests {
                requests: vec![request],
            },
        ),
        Err(_) => empty(),
    };
    drop(hold);
    Ok(answer)
}

async fn deliver(state: &DaemonState, book: &CopyRequests, request: Request) -> Result<(), Stop> {
    let (device, headers, body) = node(state, request).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, &headers, body, MAX_SIGN_IN_COPY)
        .await
        .map_err(refused)?;
    let copy: SignInCopy =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    drop(body);
    if copy.device != Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    match book.deliver(device, &copy, Instant::now()) {
        Delivery::Taken | Delivery::Unasked => Ok(()),
        Delivery::Broken => Err(refused(RefusalCode::Malformed)),
    }
}
