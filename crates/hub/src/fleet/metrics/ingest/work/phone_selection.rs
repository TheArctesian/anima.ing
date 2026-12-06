//! The K10 listener for one explicit, expiring selection on an authenticated node.

use std::time::Duration;

use axum::{
    Extension, Router,
    extract::{
        FromRequestParts as _, Request, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::StatusCode,
    response::{IntoResponse as _, Response},
    routing::get,
};
use chrono::TimeDelta;
use daemon_core::{
    phone_selection::{HubReply, MAX_MESSAGE, OFFER_SECONDS, Offered, PATH, PROTOCOL, Rechecked},
    wire::DevicePlatform,
};
use serde::de::DeserializeOwned;
use tokio::time::{Instant, timeout, timeout_at};
use uuid::Uuid;

use super::{
    DaemonState, client_of,
    remote_threads::{self, Holder},
};
use crate::{
    fleet::device_leases::{
        EnrolledPhone, Error, PhoneOffer, PhoneOffers, Platform, SelectionRequest,
        accept_enrollment_in,
    },
    ids::OperatorId,
};

const SHORT_WAIT: Duration = Duration::from_secs(2);
const OFFER_LIFE: Duration = Duration::from_secs(OFFER_SECONDS);

pub(super) fn routes() -> Router<DaemonState> {
    Router::new().route(PATH, get(open))
}

async fn open(
    State(state): State<DaemonState>,
    Extension(offers): Extension<PhoneOffers>,
    request: Request,
) -> Response {
    let Some(client) = client_of(&request) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let Some(_address) = state.turns.address(client.0) else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let (mut parts, _) = request.into_parts();
    let admitted = timeout(SHORT_WAIT, account(&state, &parts.headers)).await;
    let Ok(Some((holder, owner))) = admitted else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let Ok(upgrade) = WebSocketUpgrade::from_request_parts(&mut parts, &state).await else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let upgrade = upgrade.protocols([PROTOCOL]);
    if upgrade.selected_protocol().is_none() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    upgrade
        .max_message_size(MAX_MESSAGE)
        .max_frame_size(MAX_MESSAGE)
        .on_upgrade(move |socket| selected(socket, (state, holder, owner), offers))
}

async fn account(
    state: &DaemonState,
    headers: &axum::http::HeaderMap,
) -> Option<(Holder, OperatorId)> {
    let holder = remote_threads::holder(state, headers).await.ok()?;
    let (mut transaction, _) = holder.locked(state).await.ok()?;
    let owner = holder.owner(&mut transaction).await.ok()?.account.into();
    transaction.commit().await.ok()?;
    Some((holder, owner))
}

async fn selected(
    mut socket: WebSocket,
    (state, holder, owner): (DaemonState, Holder, OperatorId),
    offers: PhoneOffers,
) {
    let Some(offered) = read::<Offered>(&mut socket).await else {
        return;
    };
    let now = state.clock.now();
    let local_end = Instant::now() + OFFER_LIFE;
    let Ok(life) = TimeDelta::from_std(OFFER_LIFE) else {
        return;
    };
    let expires_at = now + life;
    let offer = PhoneOffer {
        account: owner,
        node: holder.device,
        selection: offered.selection,
        phone: offered.phone,
        platform: match offered.platform {
            DevicePlatform::Ios => Platform::Ios,
            DevicePlatform::Android => Platform::Android,
        },
        ends_at: expires_at,
    };
    let Ok(confirmation) = offers.offer(offer, now) else {
        return;
    };
    if send(&mut socket, HubReply::Ready { expires_at })
        .await
        .is_none()
    {
        return;
    }
    let request = tokio::select! {
        request = timeout_at(local_end, confirmation) => request.ok().and_then(Result::ok),
        _ = socket.recv() => None,
    };
    if let Some(request) = request {
        let _ = timeout_at(
            local_end,
            finish(&mut socket, (&state, &holder), (offer, request)),
        )
        .await;
    }
}

async fn finish(
    socket: &mut WebSocket,
    (state, node): (&DaemonState, &Holder),
    (offer, pending): (PhoneOffer, SelectionRequest),
) {
    let outcome = if let Some(eligible) = checked(socket, offer, state).await {
        timeout(
            SHORT_WAIT,
            enrolled(state, node, (offer, &pending, eligible)),
        )
        .await
        .unwrap_or(Err(Error::NotFound))
    } else {
        Err(Error::NotFound)
    };
    pending.answer.send_replace(Some(outcome));
    let _ = send(
        socket,
        HubReply::Done {
            enrolled: outcome.is_ok(),
        },
    )
    .await;
}

async fn checked(socket: &mut WebSocket, offer: PhoneOffer, state: &DaemonState) -> Option<bool> {
    if state.clock.now() >= offer.ends_at {
        return None;
    }
    let nonce = Uuid::new_v4();
    if send(
        socket,
        HubReply::Check {
            selection: offer.selection,
            nonce,
        },
    )
    .await
    .is_none()
    {
        return None;
    }
    let reply = read::<Rechecked>(socket).await?;
    (reply.nonce == nonce).then_some(reply.eligible)
}

async fn enrolled(
    state: &DaemonState,
    node: &Holder,
    (offer, pending, eligible): (PhoneOffer, &SelectionRequest, bool),
) -> Result<EnrolledPhone, Error> {
    let (mut transaction, _) = node.locked(state).await.map_err(|_| Error::NotFound)?;
    let owner = node
        .owner(&mut transaction)
        .await
        .map_err(|_| Error::NotFound)?;
    if OperatorId::from(owner.account) != offer.account || node.device != offer.node {
        return Err(Error::NotFound);
    }
    let result = accept_enrollment_in(
        &mut transaction,
        (offer, eligible),
        pending,
        state.clock.as_ref(),
    )
    .await?;
    transaction.commit().await.map_err(|_| Error::NotFound)?;
    result
}

async fn read<T: DeserializeOwned>(socket: &mut WebSocket) -> Option<T> {
    let Message::Text(raw) = timeout(SHORT_WAIT, socket.recv())
        .await
        .ok()?
        .and_then(Result::ok)?
    else {
        return None;
    };
    serde_json::from_str(&raw).ok()
}

async fn send(socket: &mut WebSocket, reply: HubReply) -> Option<()> {
    let reply = serde_json::to_string(&reply).ok()?;
    timeout(SHORT_WAIT, socket.send(Message::Text(reply.into())))
        .await
        .ok()?
        .ok()
}
