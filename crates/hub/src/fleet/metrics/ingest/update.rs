//! `POST /daemon/v1/update/record` and `POST /daemon/v1/update/file` (K8 Section 8.3; ROL-009,
//! ROL-010). The daemon token is the credential; a release goes only to a device to which the hub
//! tells its version now, or whose previous version it is, or, for a daemon with no `update`
//! member, the release that the hub would tell it (`rollout::release::served`, R-908 item 4). The record
//! is checked again with the public key in the program before it goes out (ROL-007), and a request
//! of it spends the "Try again" of its version that an answer carried (ROL-032). A file request
//! waits at most a minute for one of the two file turns, and holds it and the turn of its device
//! until its last byte went out, no longer than 10 minutes and no slower than the rate of that
//! deadline (`rollout::release::start_sending`, U11 review F1); it holds no turn on the database.
//! Neither the token nor the bytes reach a log (LOG-007).

use std::{net::IpAddr, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse as _, Response},
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::wire::{RefusalCode, UpdateRequest};
use futures_util::{StreamExt as _, future::ready};
use tokio_util::io::ReaderStream;

use super::{
    Error,
    admission::{Admitted, Stop, admit},
    credential,
    refusals::{self, Route},
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    turns::Turn,
};
use crate::fleet::rollout::{
    self,
    release::{FILE_TURN_WAIT, Kept, program_file, record_answer, served, start_sending},
};
use crate::ids::DeviceId;

pub(super) const RECORD_PATH: &str = "/daemon/v1/update/record";
pub(super) const FILE_PATH: &str = "/daemon/v1/update/file";

/// The request names a version and a target (K8 Section 8.3).
const BODY_LIMIT: usize = 1024;

/// The deadline of the file route: 256 MiB at a little more than 450 KB/s (K8 Section 8.3).
const FILE_DEADLINE: Duration = Duration::from_mins(10);

pub(super) fn routes() -> Router<DaemonState> {
    Router::new()
        .route(RECORD_PATH, post(record))
        .route(FILE_PATH, post(file))
}

async fn record(State(state): State<DaemonState>, request: Request) -> Response {
    within(state.deadlines.answer, serve(state, request, Part::Record)).await
}

async fn file(State(state): State<DaemonState>, request: Request) -> Response {
    within(FILE_DEADLINE, serve(state, request, Part::File)).await
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Record,
    File,
}

async fn serve(state: DaemonState, request: Request, part: Part) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    let route = match part {
        Part::Record => Route::UpdateRecord,
        Part::File => Route::UpdateFile,
    };
    let replied = async {
        let (kept, held) = released(&state, (&parts.headers, body), address, now).await?;
        match part {
            Part::Record => record_reply(&state, &kept, held.0).await,
            Part::File => Ok(file_reply(&state, &kept, held).await),
        }
    };
    match replied.await {
        Ok(response) => response,
        Err(Stop::Refused(RefusalCode::NoRelease, _)) => refusals::answer(RefusalCode::NoRelease),
        Err(stop) => state.stopped(stop, (route, client), now).await,
    }
}

/// The kept release that the device of the bearer may get, with the device and its turn.
async fn released(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    address: Turn<IpAddr>,
    now: DateTime<Utc>,
) -> Result<(Kept, (DeviceId, Turn<DeviceId>)), Stop> {
    let token =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    let Admitted { device, turn, .. } = admit(state, &token, address, now).await?;
    drop(token);
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, headers, body, BODY_LIMIT)
        .await
        .map_err(refused)?;
    let asked: UpdateRequest =
        serde_json::from_slice(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    let no_release = || refused(RefusalCode::NoRelease);
    let (shelf, public) = state.releases.clone().ok_or_else(no_release)?;
    let recorded = {
        let _request = state.turns.request().await.ok_or(Stop::Busy)?;
        rollout::recorded_machine(&state.db, device)
            .await
            .map_err(|error| Stop::Failed(Error::Rollout(error.into())))?
            .ok_or_else(no_release)?
    };
    // The program of an Anima OS machine is replaced only with the image (AOS-030).
    if recorded.anima_os {
        return Err(no_release());
    }
    let (version, target) = (
        asked.version.parse().map_err(|_| no_release())?,
        rollout::target_named(&asked.target).ok_or_else(no_release)?,
    );
    let legacy = recorded.said.is_none();
    let looked = tokio::task::spawn_blocking(move || {
        let asked = shelf.release(&public, target, version)?;
        // A folder that cannot be read names no highest release, so the legacy route serves none.
        let newest = if legacy {
            Some(shelf.newest(&public, target)?)
        } else {
            None
        };
        Some(
            [Some(asked), newest]
                .into_iter()
                .flatten()
                .collect::<Vec<Kept>>(),
        )
    })
    .await
    .ok()
    .flatten()
    .ok_or_else(no_release)?;
    let kept = served(
        &asked,
        (recorded.told, recorded.installed),
        recorded.said.as_ref(),
        &looked,
    )
    .cloned()
    .ok_or_else(no_release)?;
    Ok((kept, (device, turn)))
}

/// The record of `kept`. A machine asks for it only to make a new try, so the request spends the
/// "Try again" of that version once an answer carried `again` (ROL-032).
async fn record_reply(
    state: &DaemonState,
    kept: &Kept,
    device: DeviceId,
) -> Result<Response, Stop> {
    let Some(answer) = record_answer(kept) else {
        return Ok(refusals::answer(RefusalCode::NoRelease));
    };
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    rollout::spend_again(&state.db, device, kept.release.version)
        .await
        .map_err(|error| Stop::Failed(Error::Rollout(error.into())))?;
    Ok(refusals::json(StatusCode::OK, &answer))
}

/// The bytes of the program file; the turn of the device and a file turn end with the last byte,
/// or earlier when the file goes too slowly or too long.
async fn file_reply(
    state: &DaemonState,
    kept: &Kept,
    (device, turn): (DeviceId, Turn<DeviceId>),
) -> Response {
    let Some(file_turn) = state.file_turns.take(device, FILE_TURN_WAIT).await else {
        return busy();
    };
    let Ok((opened, length)) = program_file(kept).await else {
        return refusals::answer(RefusalCode::NoRelease);
    };
    let counted = start_sending((turn, file_turn), FILE_DEADLINE);
    let stream = ReaderStream::new(opened).take_while(move |chunk| {
        ready(counted.counts(chunk.as_ref().map_or(0, bytes::Bytes::len)))
    });
    let headers = [
        (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
        (header::CONTENT_LENGTH, length.to_string()),
        (header::CACHE_CONTROL, "no-store".to_owned()),
    ];
    (StatusCode::OK, headers, Body::from_stream(stream)).into_response()
}
