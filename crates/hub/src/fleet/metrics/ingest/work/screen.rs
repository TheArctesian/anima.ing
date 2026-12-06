//! Enrolled nodes can publish a read-only screen for one ready device generation.

use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

use axum::{
    Extension, Router,
    extract::{
        FromRequestParts as _, Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse as _, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use daemon_core::device_screen::{ScreenFrame, avcc::MAX_MESSAGE_BYTES};
use serde::{Deserialize, Serialize};
use tokio::time::{self, MissedTickBehavior};
use uuid::Uuid;

use super::{ClientAddr, DaemonState, client_of, remote_threads};
use crate::{
    fleet::sessions::device_screen::{
        PROTOCOL, node_deadline_in,
        relay::{NodeScreen, Scope, Screens},
    },
    ids::OperatorId,
};

const CHECK_EVERY: Duration = Duration::from_secs(1);
const EDGE_WAIT: Duration = Duration::from_secs(2);
const MAX_HEADER: usize = 2 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Requested {
    lease: Uuid,
    generation: NonZeroU32,
}

#[derive(Serialize)]
struct Audience {
    viewers: u32,
}

pub(super) fn routes() -> Router<DaemonState> {
    Router::new().route("/daemon/v3/device-screen", get(open))
}

async fn open(
    State(state): State<DaemonState>,
    Extension(screens): Extension<Screens>,
    Query(requested): Query<Requested>,
    request: axum::extract::Request,
) -> Response {
    let Some(client) = client_of(&request) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let (mut parts, _) = request.into_parts();
    let Some(room) = time::timeout(
        EDGE_WAIT,
        Publisher::open(&state, requested, &parts.headers, client),
    )
    .await
    .ok()
    .flatten() else {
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
        .max_message_size(MAX_MESSAGE_BYTES)
        .max_frame_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| publish(socket, state, room, screens))
}

struct Publisher {
    holder: remote_threads::Holder,
    scope: Scope,
}

impl Publisher {
    async fn open(
        state: &DaemonState,
        requested: Requested,
        headers: &HeaderMap,
        client: ClientAddr,
    ) -> Option<Self> {
        let _turn = state.turns.address(client.0)?;
        let holder = remote_threads::holder(state, headers).await.ok()?;
        let (mut transaction, _) = holder.locked(state).await.ok()?;
        let owner = holder.owner(&mut transaction).await.ok()?;
        let scope = Scope {
            account: OperatorId::from(owner.account),
            lease: requested.lease,
            generation: requested.generation,
            node: holder.device,
        };
        node_deadline_in(&mut transaction, scope, state.clock.as_ref())
            .await
            .ok()?;
        transaction.commit().await.ok()?;
        Some(Self { holder, scope })
    }

    async fn deadline(&self, state: &DaemonState) -> Option<DateTime<Utc>> {
        let (mut transaction, _) = self.holder.locked(state).await.ok()?;
        let end = node_deadline_in(&mut transaction, self.scope, state.clock.as_ref())
            .await
            .ok()?;
        transaction.commit().await.ok()?;
        Some(end)
    }
}

async fn publish(
    mut socket: WebSocket,
    state: DaemonState,
    publisher: Publisher,
    screens: Screens,
) {
    let Some(mut deadline) = current(&state, &publisher).await else {
        return;
    };
    let Ok(mut node) = screens.attach(publisher.scope) else {
        return;
    };
    let mut closed = node.closed();
    let mut viewers = node.viewers();
    let mut check = time::interval(CHECK_EVERY);
    check.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut header = None;
    let count = *viewers.borrow_and_update();
    if audience(&mut socket, count).await.is_none() {
        return;
    }
    loop {
        tokio::select! {
            biased;
            _ = closed.changed() => break,
            _ = check.tick() => match current(&state, &publisher).await {
                Some(end) => deadline = end,
                None => break,
            },
            Ok(()) = viewers.changed() => {
                let count = *viewers.borrow_and_update();
                if audience(&mut socket, count).await.is_none() {
                    break;
                }
            }
            message = socket.recv() => {
                let Some(Ok(message)) = message else { break };
                if state.clock.now() >= deadline ||
                    read(&mut node, &mut header, message, *viewers.borrow()).is_none()
                {
                    break;
                }
            }
        }
    }
}

async fn current(state: &DaemonState, publisher: &Publisher) -> Option<DateTime<Utc>> {
    time::timeout(EDGE_WAIT, publisher.deadline(state))
        .await
        .ok()?
}

async fn audience(socket: &mut WebSocket, viewers: u32) -> Option<()> {
    let text = serde_json::to_string(&Audience { viewers }).ok()?;
    time::timeout(EDGE_WAIT, socket.send(Message::Text(text.into())))
        .await
        .ok()?
        .ok()
}

fn read(
    node: &mut NodeScreen,
    header: &mut Option<ScreenFrame>,
    message: Message,
    viewers: u32,
) -> Option<()> {
    match message {
        Message::Text(text) if header.is_none() && text.len() <= MAX_HEADER => {
            *header = Some(serde_json::from_slice(text.as_bytes()).ok()?);
        }
        Message::Binary(bytes) => {
            let frame = header.take();
            if viewers > 0 {
                node.publish(frame, bytes.as_ref().into(), Instant::now())
                    .ok()?;
            }
        }
        Message::Ping(_) | Message::Pong(_) => {}
        _ => return None,
    }
    Some(())
}
