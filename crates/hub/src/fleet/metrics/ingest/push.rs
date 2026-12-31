//! `POST /daemon/v1/push` (K8 Sections 4 and 6; MET-015, MET-017, MET-018).
//! The checks run in K8's order, the bearer before the body is read, and stop at the first refusal.
//! A device whose metrics source is not `daemon` refuses the token (WP-54 T3b).
//! The body is wiped on drop and never logged; a parse error, which may quote it, is dropped
//! unread; the token is matched by hash and never reaches an event, a log or an answer (LOG-007).

mod batch;
mod folders;
mod samples;
pub(super) mod session_reads;
pub(super) mod sign_ins;
pub(super) mod thread_upload;
mod threshold;

use std::net::IpAddr;

use async_graphql::ID;
use axum::{
    body::Body,
    extract::Request,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse as _, Response},
};
use base64::Engine as _;
use chrono::{DateTime, Utc};
use daemon_core::{
    device_key::KeyId,
    readings::Drive,
    wire::{
        Accepted, Batch, KeyVersion, PushAccepted, RefusalCode, THREAD_PROGRAMS, UpdateInstruction,
    },
};

use super::{
    admission::{Admitted, Stop, admit},
    credential,
    device_key::{self, Signed},
    keys,
    refusals::{self, Route},
    routes::{DaemonState, busy, client_of, read_body, unmounted},
    screen_sharing,
    turns::Turn,
};
use crate::{
    fleet::metrics::{self, Battery, Gpu, MetricSample, MetricsAdded, Readings},
    fleet::{agent_threads, agent_usage, devices::Distribution, rollout},
    ids::DeviceId,
};
use batch::{Push, Receipts, Written};
use daemon_core::wire::directory::{Exchange, Message};
use samples::Rows;
use sign_ins::Copies;

const PATH: &str = "/daemon/v1/push";

/// The push body limit (K8 Section 1, MET-017).
const BODY_LIMIT: usize = 512 * 1024;

/// Takes a batch from the daemon of the bearer token: `204` once it is stored, `200` with
/// `Accepted` when the batch had a `keys` member (K-E5 Section 2.1) or the device has a pending
/// screen-sharing setup (K8 Section 11), or the first refusal of K8 Section 6, written to the
/// event log without the token.
pub(super) async fn serve_push(state: DaemonState, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    let copies = parts.extensions.get::<Copies>().cloned();
    match push(
        &state,
        (&parts.headers, body, copies.as_deref()),
        address,
        now,
    )
    .await
    {
        Ok(None) => StatusCode::NO_CONTENT.into_response(),
        Ok(Some(accepted)) => refusals::json(StatusCode::OK, &accepted),
        Err(stop) => state.stopped(stop, (Route::Push, client), now).await,
    }
}

fn wants_accounts(batch: &Accepted) -> bool {
    batch
        .agent_usage
        .as_ref()
        .is_some_and(|usage| usage.accounts.is_some())
}

/// A list of the batch as the rows of the store; `None` when the batch did not bring it.
fn converted<T, U: From<T>>(list: Option<Vec<T>>) -> Option<Vec<U>> {
    list.map(|list| list.into_iter().map(U::from).collect())
}

fn confirmed_threads(
    threads: Option<&daemon_core::wire::ThreadSummaries>,
    signed: Signed,
) -> Option<&daemon_core::wire::ThreadSummaries> {
    threads.filter(|_| signed == Signed::Confirmed)
}

async fn push(
    state: &DaemonState,
    (headers, body, copies): (&HeaderMap, Body, Option<&dyn sign_ins::SignInCopies>),
    address: Turn<IpAddr>,
    now: DateTime<Utc>,
) -> Result<Option<PushAccepted>, Stop> {
    let token =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    // One push per device at a time, and the body is read only under this turn (MET-017).
    let Admitted {
        device,
        name,
        turn: _turn,
    } = admit(state, &token, address, now).await?;
    let (accepted, verified_key) = match signed_batch(state, (headers, body), device, now).await? {
        Ok(batch) => batch,
        Err(message) => return Ok(Some(folders::reply(state, device, message))),
    };
    let signed = Signed::by(verified_key.as_ref());
    // A device with no `confirmed` key keeps its metrics, but no thread summary (K10 Section
    // 15.8).
    let agent_threads = confirmed_threads(accepted.agent_threads.as_ref(), signed);
    let wants_salt = wants_accounts(&accepted);
    let rows = samples::rows(&accepted.points);
    let gpus: Option<Vec<Gpu>> = converted(accepted.gpus);
    let drives: Option<Vec<Drive>> = converted(accepted.drives);
    let batteries: Option<Vec<Battery>> = converted(accepted.batteries);
    let distribution = accepted.distribution.as_deref().and_then(Distribution::new);
    let pushed = Push {
        device,
        name: &name,
        token: token.hash(),
        gpus: gpus.as_deref(),
        drives: drives.as_deref(),
        batteries: batteries.as_deref(),
        network_interfaces: accepted.network_interfaces.as_deref(),
        inventory: accepted.inventory.as_ref(),
        distribution: distribution.as_ref(),
        hardware: accepted.hardware.as_ref(),
        location: accepted.location.as_ref(),
        containers: accepted.containers.as_ref(),
        daemon_version: accepted.daemon_version.as_deref(),
        daemon_build: accepted.daemon_build.as_ref(),
        update: accepted.update.as_ref(),
        os_reports: (accepted.os_update.as_ref(), accepted.machine_check.as_ref()),
        keep_awake: accepted.keep_awake,
        agent_usage: accepted.agent_usage.as_ref(),
        agent_threads,
        session_references: accepted.session_references.as_ref(),
        sign_ins: accepted.sign_ins.as_ref(),
        copies,
        threshold_verification: verified_key.as_ref().map(|key| (key, state.clock.as_ref())),
    };
    drop(token);
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    match batch::write(&state.db, &state.bus, (pushed, &rows), now).await {
        Ok(Written::Kept(kept, receipts)) => {
            state.feed.observe(device, accepted.storage, now);
            if kept > 0 {
                publish(state, device, &rows).await;
            }
            let details = (accepted.keys, wants_salt, receipts);
            answer(state, (device, signed), details, (now, headers)).await
        }
        Ok(Written::Refused(code)) => Err(Stop::Refused(code, Some(device))),
        Err(error) => Err(Stop::Failed(error)),
    }
}

/// The batch of the body, checked, and whether a `confirmed` key signed it.
async fn signed_batch(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Result<(Accepted, Option<KeyId>), Message>, Stop> {
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, headers, body, BODY_LIMIT)
        .await
        .map_err(refused)?;
    let subject = daemon_core::device_key::Subject::Body(&body);
    let signed =
        device_key::verified(state, (headers, subject), (device, ("POST", PATH)), now).await?;
    if let Ok(batch) = serde_json::from_slice::<Batch>(&body) {
        return Ok(Ok((
            batch.check(device.into(), now).map_err(refused)?,
            signed,
        )));
    }
    let exchange =
        serde_json::from_slice::<Exchange>(&body).map_err(|_| refused(RefusalCode::Malformed))?;
    if exchange.device != uuid::Uuid::from(device) {
        return Err(refused(RefusalCode::WrongDevice));
    }
    Ok(Err(exchange.storage_directory))
}

/// The optional members of the answer to a stored batch.
async fn answer(
    state: &DaemonState,
    (device, signed): (DeviceId, Signed),
    (held, wants_salt, receipts): (Option<Vec<KeyVersion>>, bool, Receipts),
    (now, headers): (DateTime<Utc>, &HeaderMap),
) -> Result<Option<PushAccepted>, Stop> {
    // The runs of each copy that a sign-out on the node deleted stop (OD-THR157 A).
    if let Some(after) = receipts.after {
        after();
    }
    let keys = match held {
        Some(held) => keys::current(state, device, &held, now).await,
        None => None,
    };
    let account_salt = if wants_salt {
        Some(account_salt(state).await?)
    } else {
        None
    };
    // Each accepted push carries the open setup, also with no `keys` member (K8 Section 11).
    let screen_sharing = screen_sharing::asked(state, device).await;
    // Asked until a renewal brings a new key (K8 Section 12).
    let failed = |error: sqlx::Error| Stop::Failed(error.into());
    let rotate_key = signed == Signed::Confirmed
        && device_key::store::rotation_asked(&state.db, device)
            .await
            .map_err(failed)?;
    // A device with no key may not know the hub, whose identity its proof signs
    // (R-812).
    let hub = match signed {
        Signed::NoKey => Some(
            device_key::store::identity(&state.db)
                .await
                .map_err(failed)?
                .0,
        ),
        Signed::Confirmed => None,
    };
    let (browse_folders, storage_folders) = folders::settings(state, device, headers).await;
    let update = update(state, device, now).await?;
    let thread_marks = agent_threads::marks::asked(&state.db, device, now)
        .await
        .map_err(failed)?;
    let accepted = PushAccepted {
        browse_folders,
        storage_folders,
        request_estimate: request_estimate(state, device, (now, headers)).await,
        keys,
        update,
        // This hub takes one account for each profile (K8 Section 8.2, R-784).
        account_profiles: wants_salt.then_some(true),
        // This hub keeps the profile of each account (K8 Section 8.2, OD-E37).
        profile_handles: wants_salt.then_some(true),
        account_salt,
        // Beside the receipt only: a daemon that sends no threads needs no list (K8 Section 8.2).
        thread_programs: receipts
            .threads
            .is_some()
            .then(|| THREAD_PROGRAMS.map(str::to_owned).to_vec()),
        thread_marks,
        agent_threads: receipts.threads,
        session_references: receipts.sessions,
        sign_ins: receipts.sign_ins,
        screen_sharing,
        keep_awake: receipts.keep_awake,
        rotate_key,
        hub,
    };
    Ok((accepted != PushAccepted::default()).then_some(accepted))
}

/// Whether the hub asks for an estimate of the place, of a daemon that said that it can give one.
async fn request_estimate(
    state: &DaemonState,
    device: DeviceId,
    (now, headers): (DateTime<Utc>, &HeaderMap),
) -> Option<bool> {
    if headers.get("x-anima-estimate").is_none_or(|v| v != "1") {
        return None;
    }
    let asked = crate::fleet::devices::map::request_estimate(&state.db, device, now).await;
    Some(asked.unwrap_or(false))
}

/// The version that the rollouts of the hub ask of the device (K8 Section 8.2); none when the hub
/// keeps no releases (ROL-008).
async fn update(
    state: &DaemonState,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<UpdateInstruction>, Stop> {
    if state.releases.is_none() {
        return Ok(None);
    }
    let told = rollout::push::instruct(&state.db, device, now)
        .await
        .map_err(|error| Stop::Failed(error.into()))?;
    Ok(told.map(|told| UpdateInstruction {
        version: told.version.to_string(),
        again: told.again,
    }))
}

/// The account salt of the hub in standard base64, for the daemon to make the keys of its
/// accounts (K8 Section 8.2; AIS-022, R-313).
async fn account_salt(state: &DaemonState) -> Result<String, Stop> {
    let salt = agent_usage::accounts::salt(&state.db)
        .await
        .map_err(|error| Stop::Failed(error.into()))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(salt))
}

/// Publishes the newest point of the batch on the live feed with the device's readings as
/// stored (MET-005). A failed read is logged; the batch is stored and stays accepted.
async fn publish(state: &DaemonState, device: DeviceId, rows: &Rows) {
    let Some(at) = rows.values.iter().map(|value| value.at).max() else {
        return;
    };
    let readings = match metrics::readings(&state.db, &[device], at).await {
        Ok(mut found) => found.remove(&device).unwrap_or_else(|| Readings::empty(at)),
        Err(error) => {
            tracing::error!(
                fault = error.fault(),
                "a daemon batch could not be published"
            );
            return;
        }
    };
    let samples = rows
        .values
        .iter()
        .filter(|value| value.at == at)
        .filter_map(|value| MetricSample::served(&value.sample))
        .collect();
    state.feed.publish(MetricsAdded {
        device_id: ID(device.to_string()),
        at,
        samples,
        readings,
    });
}
