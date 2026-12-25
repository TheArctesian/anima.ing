//! `POST /daemon/v1/enrol`, `POST /daemon/v1/push`, `POST /daemon/v1/renew`,
//! `POST /daemon/v1/keys/fetch` and `POST /daemon/v1/screen-sharing/vnc` (K8 Sections 1, 3 to 6,
//! 11; K-E5 Section 2.1); the push itself is answered in `push`, the fetch in `keys`, the
//! screen-sharing report in `screen_sharing`.
//!
//! Signed out of GraphQL: the enrolment code in the body or the daemon token in the
//! `Authorization` header is the only credential. A body is read only up to its limit, held in
//! a buffer wiped on drop, and never logged; a parse error is dropped unread, since its text
//! may quote the body (LOG-007). Every refusal is `{"error":"<CODE>"}`.

use std::{future::Future, net::IpAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::CONTENT_LENGTH},
    response::Response,
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::device_key::Proof;
use daemon_core::wire::{
    DaemonToken, EnrolRequest, Enrolled, EnrolmentCode, KeyOffer, RefusalCode, TOKEN_BYTES,
};
use sqlx::PgPool;
use updater_signature::PublicKey;
use zeroize::Zeroizing;

use super::{
    Error,
    admission::Stop,
    device_key, enrolment, keys, managed_code, push, random,
    refusals::{self, Recorder, Refused, Route},
    renewal, screen_sharing,
    turns::{DAEMON_REQUESTS, Turns},
    update, work,
};
use crate::{
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::{Bus, ClientAddr},
        metrics::Feed,
        rollout::release::{FileTurns, Shelf, public_key},
    },
};

/// The enrol and renew bodies are small JSON objects (K8 Section 1).
pub(super) const BODY_LIMIT: usize = 4 * 1024;

/// How long a daemon request may take, in its parts.
#[derive(Clone, Copy)]
pub(in crate::fleet::metrics) struct Deadlines {
    /// The whole answer. Each request is a few small writes, so a slower one is a stuck
    /// database, and the daemon is told to try again (as `/push`, NET-002).
    pub(in crate::fleet::metrics) answer: Duration,
    /// The body's arrival. A slower body is answered `UNAVAILABLE`, so a body that never ends
    /// holds no turn but its device's past this (K8 Section 1).
    pub(in crate::fleet::metrics) body: Duration,
    /// The wait for a database turn (`turns`, K8 Section 6).
    pub(in crate::fleet::metrics) request: Duration,
}

impl Deadlines {
    /// The hub's deadlines (K8 Sections 1 and 6).
    pub(in crate::fleet::metrics) const HUB: Self = Self {
        answer: Duration::from_secs(10),
        body: Duration::from_secs(5),
        request: Duration::from_secs(2),
    };
}

#[derive(Clone)]
pub(super) struct DaemonState {
    pub(super) db: PgPool,
    pub(super) feed: Feed,
    pub(super) bus: Bus,
    pub(super) clock: Arc<dyn Clock>,
    /// Opens the operational key a daemon fetches (K-E5 Section 2.1).
    pub(super) vault: Vault,
    pub(super) turns: Turns,
    recorder: Recorder,
    pub(super) deadlines: Deadlines,
    /// The folder of the kept releases (ROL-008) and the key that checks each of them again before
    /// it goes out (ROL-007); `None`: the hub gives no release.
    pub(super) releases: Option<(Shelf, PublicKey)>,
    pub(super) file_turns: FileTurns,
}

/// `POST /daemon/v1/enrol`, `POST /daemon/v1/push`, `POST /daemon/v1/renew` and
/// `POST /daemon/v1/keys/fetch`, each answering within ten seconds (K8). `vault` opens the
/// operational keys a daemon fetches (R-147). The routes of the session reads need the hub's
/// one `agent_threads::sessions::Reads` as an `Extension` (K8 Section 13.2), and the upload of
/// thread entries its one `agent_threads::Arrivals`.
/// The caller mounts it inside `crate::logged` and behind the permitted-networks layer, whose
/// client address every refusal event names (NET-002); without that layer each request is
/// refused as `UNAVAILABLE`. `releases` is the folder of the kept daemon releases (ROL-008), and
/// `file_turns` the hub's one set of turns of the file route, which the rollouts read too.
pub fn daemon_router(
    (db, bus, clock): (PgPool, Bus, Arc<dyn Clock>),
    feed: Feed,
    vault: Vault,
    (releases, file_turns): (Option<Shelf>, FileTurns),
) -> Router {
    let recorder = Recorder::new(db.clone(), bus.clone());
    routes(DaemonState {
        db,
        feed,
        bus,
        clock,
        vault,
        turns: Turns::new(DAEMON_REQUESTS, Deadlines::HUB.request),
        recorder,
        deadlines: Deadlines::HUB,
        releases: releases.zip(public_key().ok()),
        file_turns,
    })
}

/// The test seam of [`daemon_router`]: the deadlines are a parameter, so a test of one need not
/// wait for the hub's.
#[cfg(test)]
pub(in crate::fleet::metrics) fn daemon_router_within(
    db: PgPool,
    bus: Bus,
    clock: Arc<dyn Clock>,
    deadlines: Deadlines,
) -> Router {
    let recorder = Recorder::new(db.clone(), bus.clone());
    routes(DaemonState {
        db,
        feed: Feed::new(),
        bus,
        clock,
        vault: crate::fleet::credentials::test_vault(),
        turns: Turns::new(DAEMON_REQUESTS, deadlines.request),
        recorder,
        deadlines,
        releases: None,
        file_turns: FileTurns::default(),
    })
}

/// The test seam of the update routes: [`daemon_router_within`] with the folder of the kept
/// releases, checked with the key of the test in place of the key in the program.
#[cfg(test)]
pub(in crate::fleet::metrics) fn daemon_router_holding(
    db: PgPool,
    clock: Arc<dyn Clock>,
    releases: (Shelf, PublicKey),
) -> Router {
    let bus = Bus::new(16);
    let recorder = Recorder::new(db.clone(), bus.clone());
    routes(DaemonState {
        db,
        feed: Feed::new(),
        bus,
        clock,
        vault: crate::fleet::credentials::test_vault(),
        turns: Turns::new(DAEMON_REQUESTS, Deadlines::HUB.request),
        recorder,
        deadlines: Deadlines::HUB,
        releases: Some(releases),
        file_turns: FileTurns::default(),
    })
}

fn routes(state: DaemonState) -> Router {
    Router::new()
        .route("/daemon/v1/enrol", post(enrol))
        .route("/daemon/v1/push", post(push))
        .route(push::thread_upload::PATH, post(push::thread_upload::serve))
        .merge(push::session_reads::routes())
        .merge(push::sign_ins::routes())
        .merge(managed_code::code_routes())
        .merge(managed_code::workspace_routes())
        .route(renewal::PATH, post(renew))
        .merge(device_key::routes())
        .merge(keys::routes())
        .merge(screen_sharing::routes())
        .merge(work::routes())
        .merge(update::routes())
        .with_state(state)
}

async fn enrol(State(state): State<DaemonState>, request: Request) -> Response {
    let limit = state.deadlines.answer;
    within(limit, serve_enrol(state, request)).await
}

async fn push(State(state): State<DaemonState>, request: Request) -> Response {
    let limit = state.deadlines.answer;
    within(limit, push::serve_push(state, request)).await
}

async fn renew(State(state): State<DaemonState>, request: Request) -> Response {
    let limit = state.deadlines.answer;
    within(limit, renewal::serve_renew(state, request)).await
}

/// The answer, or `UNAVAILABLE` once `limit` has passed. Dropping the late answer rolls back
/// its open transaction; a code it already redeemed stays used (MET-012).
pub(super) async fn within(limit: Duration, answer: impl Future<Output = Response>) -> Response {
    tokio::time::timeout(limit, answer)
        .await
        .unwrap_or_else(|_| {
            tracing::warn!("a daemon request was not answered in time");
            refusals::answer(RefusalCode::Unavailable)
        })
}

/// Swaps an enrolment code for a daemon token (K8 Section 3). Every bad code, every malformed
/// body and a code whose device was revoked or deleted meanwhile gets the same
/// `ENROLMENT_REFUSED`.
async fn serve_enrol(state: DaemonState, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let refused = |code| Refused {
        route: Route::Enrol,
        code,
        client,
        device: None,
    };
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    let code = match read_body(&state, &parts.headers, body, BODY_LIMIT).await {
        Ok(body) => serde_json::from_slice::<EnrolRequest>(&body).ok(),
        Err(code) => {
            drop(address);
            return state.refuse(refused(code), now).await;
        }
    };
    // One turn covers the redeem and the enrolment: a code used by the one must not meet a
    // busy answer before the other. A refusal is written after the turns end (K8 Section 6).
    let enrolled = match code {
        Some(EnrolRequest { code, key }) => {
            // Made before the code is redeemed, so a failed random source uses up no code.
            let token = match new_token() {
                Ok(token) => token,
                Err(error) => return unavailable(&error),
            };
            let Some(_request) = state.turns.request().await else {
                return busy();
            };
            let key = key.as_ref().map(|key| (key, client.0));
            redeem_and_enrol(&state, (&code, token, key), now).await
        }
        None => Ok(None),
    };
    drop(address);
    match enrolled {
        Ok(Some(enrolled)) => refusals::json(StatusCode::OK, &enrolled),
        Ok(None) | Err(Error::NoDevice) => {
            state
                .refuse(refused(RefusalCode::EnrolmentRefused), now)
                .await
        }
        Err(error) => unavailable(&error),
    }
}

/// The enrolment `code` gives at `now`, handing out `token` and confirming `key`; `None` when
/// the code is not usable, its device cannot take it, or the proof of the key is wrong. The
/// code is used then too (K10 Section 15.4).
async fn redeem_and_enrol(
    state: &DaemonState,
    (code, token, key): (&EnrolmentCode, DaemonToken, Option<(&KeyOffer, IpAddr)>),
    now: DateTime<Utc>,
) -> Result<Option<Enrolled>, Error> {
    let Some(redeemed) = enrolment::redeem(&state.db, code, now).await? else {
        return Ok(None);
    };
    let proof = Proof::Enrol {
        code: code.expose(),
    };
    if key.is_some_and(|(key, _)| !key.proves(&proof)) {
        return Ok(None);
    }
    enrolment::enrol(&state.db, &state.bus, (redeemed, token, key), now).await
}

impl DaemonState {
    /// The answer to a request that stopped short: a refusal is written to the event log
    /// first, `UNAVAILABLE` is not.
    pub(super) async fn stopped(
        &self,
        stop: Stop,
        (route, client): (Route, ClientAddr),
        now: DateTime<Utc>,
    ) -> Response {
        match stop {
            Stop::Refused(code, device) => {
                let refused = Refused {
                    route,
                    code,
                    client,
                    device,
                };
                self.refuse(refused, now).await
            }
            Stop::Failed(error) => unavailable(&error),
            Stop::Busy => busy(),
        }
    }

    /// Answers the refusal after writing its event; a failed write is logged and the answer
    /// stays the refusal.
    pub(super) async fn refuse(&self, refused: Refused, now: DateTime<Utc>) -> Response {
        if let Err(error) = self.recorder.record(&refused, now).await {
            tracing::error!(%error, "a daemon refusal could not be written to the event log");
        }
        refusals::answer(refused.code)
    }
}

/// The client address the permitted-networks layer put on the request (NET-002).
pub(super) fn client_of(request: &Request) -> Option<ClientAddr> {
    request.extensions().get::<ClientAddr>().copied()
}

/// Without the permitted-networks layer a request has no checked client address; it is refused
/// rather than served (fail closed).
pub(super) fn unmounted() -> Response {
    tracing::error!("a daemon route is mounted without the permitted-networks layer");
    refusals::answer(RefusalCode::Unavailable)
}

/// The hub cannot answer now; the error's text is fixed and holds no value (LOG-007).
pub(super) fn unavailable(error: &Error) -> Response {
    tracing::error!(%error, "a daemon request could not be answered");
    refusals::answer(RefusalCode::Unavailable)
}

/// Another request has the turn this one needs (`turns`). Not an error and not an event: the
/// daemon keeps its points and tries again (K8 Section 6).
pub(super) fn busy() -> Response {
    refusals::answer(RefusalCode::Unavailable)
}

/// A new token from the OS random source.
pub(super) fn new_token() -> Result<DaemonToken, Error> {
    let bytes = random::<TOKEN_BYTES>()?;
    Ok(DaemonToken::from_random(*bytes))
}

/// The body, read up to `limit` bytes into a buffer wiped on drop; `TOO_LARGE` past it, or at
/// once when the declared length is past it, and `UNAVAILABLE` when it has not arrived within
/// the state's body deadline (K8 Section 1).
pub(super) async fn read_body(
    state: &DaemonState,
    headers: &HeaderMap,
    body: Body,
    limit: usize,
) -> Result<Zeroizing<Vec<u8>>, RefusalCode> {
    let declared = headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<usize>().ok());
    if declared.is_some_and(|length| length > limit) {
        return Err(RefusalCode::TooLarge);
    }
    let bytes = tokio::time::timeout(state.deadlines.body, to_bytes(body, limit))
        .await
        .map_err(|_| RefusalCode::Unavailable)?
        .map_err(|_| RefusalCode::TooLarge)?;
    Ok(Zeroizing::new(Vec::from(bytes)))
}
