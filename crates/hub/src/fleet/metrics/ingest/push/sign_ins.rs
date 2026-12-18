//! A node's long request for the copy of a sign-in, and its copy (K8 Sections 14.3 and 14.5,
//! TH205). The bytes pass through the hub's book of copy requests to the mutation that asked: no
//! table, event or log line of these routes holds a byte, its base64, a path or a `request`
//! value (LOG-007), and a refusal never echoes the body. The body buffers are wiped on drop.

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use axum::{
    Extension, Router,
    extract::{Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::wire::{
    MAX_SIGN_IN_COPY, RefusalCode, SignInCopy, SignInRequest, SignInRequests, SignInRequestsPoll,
    SignIns, SignInsReceipt,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    super::{
        admission::Stop,
        refusals::{self, Route},
        routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    },
    session_reads::node,
};
use crate::{fleet::events::Bus, ids::DeviceId};

/// How long the hub holds a request with no copy for the node (K8 Section 14.3).
const HELD: Duration = Duration::from_secs(25);
/// The largest body of a long request (K8 Section 14).
const MAX_POLL: usize = 4096;

/// What runs after the commit of a push that deleted copies of sign-ins: their runs stop.
pub type AfterCommit = Box<dyn FnOnce() + Send>;
/// The failure of the owner of the copies, kept only as the source of [`super::super::Error`].
pub type CopiesError = Box<dyn std::error::Error + Send + Sync>;
/// The value that the hub's router layers on the daemon routes.
pub(in crate::fleet::metrics::ingest) type Copies = Arc<dyn SignInCopies>;

/// What the long request, the copy and the push ask of the owner of the copies of sign-ins (K8
/// Section 14). `bots` owns the book of requests and the table of the reported states; wiring
/// implements this over them (`routing::sign_in_copies`), so that `metrics` does not import
/// `bots` (K3).
#[async_trait]
pub trait SignInCopies: Send + Sync {
    /// Only for an admitted, owner-selected supervised launch.
    async fn for_launch(
        &self,
        _source: DeviceId,
        _program: &str,
    ) -> Option<daemon_core::wire::SignInBytes> {
        None
    }

    /// Holds the long request of `device` for at most `held`: `None` while another is open or
    /// the hub stops, else the request that came, if one did.
    async fn wait(&self, device: DeviceId, held: Duration) -> Option<Option<SignInRequest>>;

    /// Gives `copy` from `device` to the request that it names; `true` when the body broke K8
    /// Section 14.5, whether or not a request matched.
    fn deliver(&self, device: DeviceId, copy: &SignInCopy) -> bool;

    /// Stores the sign-in states of `device` in the push transaction; the step that it returns
    /// runs after the commit.
    ///
    /// # Errors
    /// The store or the audit entry failed.
    async fn record(
        &self,
        conn: &mut PgConnection,
        (bus, device, now): (&Bus, DeviceId, DateTime<Utc>),
        report: &SignIns,
    ) -> Result<(SignInsReceipt, AfterCommit), CopiesError>;
}

/// The two routes of K8 Sections 14.3 and 14.5. The copies come as an extension that the hub's
/// router layers on.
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
    Extension(copies): Extension<Copies>,
    request: Request,
) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    match held(&state, copies.as_ref(), request).await {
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
    Extension(copies): Extension<Copies>,
    request: Request,
) -> Response {
    within(state.deadlines.answer, async {
        let Some(client) = client_of(&request) else {
            return unmounted();
        };
        let now = state.clock.now();
        match deliver(&state, copies.as_ref(), request).await {
            Ok(()) => empty(),
            Err(stop) => state.stopped(stop, (Route::SignInCopy, client), now).await,
        }
    })
    .await
}

async fn held(
    state: &DaemonState,
    copies: &dyn SignInCopies,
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
    Ok(match copies.wait(device, HELD).await {
        None => busy(),
        Some(Some(request)) => refusals::json(
            StatusCode::OK,
            &SignInRequests {
                requests: vec![request],
            },
        ),
        Some(None) => empty(),
    })
}

async fn deliver(
    state: &DaemonState,
    copies: &dyn SignInCopies,
    request: Request,
) -> Result<(), Stop> {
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
    if copies.deliver(device, &copy) {
        return Err(refused(RefusalCode::Malformed));
    }
    Ok(())
}
