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
use daemon_core::device_screen::{
    ScreenFrame,
    avcc::MAX_MESSAGE_BYTES,
    wire::{CAPTURE_WINDOW_MS, HubControl, MAX_HEADER, NODE_PATH, NodeControl},
};
use serde::Deserialize;
use tokio::time::{self, MissedTickBehavior};
use uuid::Uuid;

use super::{ClientAddr, DaemonState, client_of, remote_threads};
use crate::{
    fleet::sessions::device_screen::{
        PROTOCOL, node_deadline_in,
        relay::{Audience, NodeScreen, Scope, Screens},
    },
    ids::OperatorId,
};

const CHECK_EVERY: Duration = Duration::from_secs(1);
const EDGE_WAIT: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Requested {
    lease: Uuid,
    generation: NonZeroU32,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NodeText {
    Frame(ScreenFrame),
    Control(NodeControl),
}

enum Received {
    Picture,
    Permit(u32),
}

pub(super) fn routes() -> Router<DaemonState> {
    Router::new().route(NODE_PATH, get(open))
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
        let ready = node_deadline_in(&mut transaction, scope, state.clock.as_ref()).await;
        transaction.commit().await.ok()?;
        ready.ok()?;
        Some(Self { holder, scope })
    }

    async fn deadline(&self, state: &DaemonState) -> Option<DateTime<Utc>> {
        let (mut transaction, _) = self.holder.locked(state).await.ok()?;
        let end = node_deadline_in(&mut transaction, self.scope, state.clock.as_ref()).await;
        // Commit the lease book's lapse even if the current screen permit is refused.
        transaction.commit().await.ok()?;
        end.ok()
    }
}

async fn publish(
    mut socket: WebSocket,
    state: DaemonState,
    publisher: Publisher,
    screens: Screens,
) {
    let Some(deadline) = current(&state, &publisher).await else {
        return;
    };
    let Ok(node) = screens.attach(publisher.scope) else {
        return;
    };
    let mut closed = node.closed();
    let mut viewers = node.viewers();
    let mut check = time::interval(CHECK_EVERY);
    check.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut stream = Capture {
        node,
        deadline,
        header: None,
        permit: None,
    };
    let audience = *viewers.borrow_and_update();
    if stream.audience(&mut socket, audience).await.is_none() {
        return;
    }
    loop {
        tokio::select! {
            biased;
            _ = closed.changed() => break,
            _ = check.tick() => match current(&state, &publisher).await {
                Some(end) => stream.deadline = end,
                None => break,
            },
            Ok(()) = viewers.changed() => {
                let audience = *viewers.borrow_and_update();
                if stream.audience(&mut socket, audience).await.is_none() {
                    break;
                }
            }
            message = socket.recv() => {
                let Some(Ok(message)) = message else { break };
                if stream.receive(&mut socket, (&state, &publisher), message).await.is_none() {
                    break;
                }
            }
        }
    }
}

struct Capture {
    node: NodeScreen,
    deadline: DateTime<Utc>,
    header: Option<ScreenFrame>,
    permit: Option<MediaPermit>,
}

struct MediaPermit {
    until: Instant,
    joins: u64,
}

#[derive(Clone, Copy)]
enum Media {
    Relay(u64),
    Drain,
    Refuse,
}

impl Capture {
    async fn audience(&mut self, socket: &mut WebSocket, audience: Audience) -> Option<()> {
        if audience.viewers == 0 {
            self.node.pause();
        }
        send_control(
            socket,
            HubControl::Audience {
                viewers: audience.viewers,
                joins: audience.joins,
            },
        )
        .await
    }

    async fn receive(
        &mut self,
        socket: &mut WebSocket,
        (state, publisher): (&DaemonState, &Publisher),
        message: Message,
    ) -> Option<()> {
        if state.clock.now() >= self.deadline {
            self.deadline = current(state, publisher).await?;
        }
        let media = self.media(self.node.audience()?);
        match read(&mut self.node, &mut self.header, message, media)? {
            Received::Picture => Some(()),
            Received::Permit(challenge) => {
                self.deadline = current(state, publisher).await?;
                let audience = self.node.audience()?;
                let permit_ms = permit_time(state.clock.now(), self.deadline, audience.viewers);
                self.permit = (permit_ms > 0).then(|| MediaPermit {
                    until: Instant::now() + Duration::from_millis(u64::from(permit_ms)),
                    joins: audience.joins,
                });
                send_control(
                    socket,
                    HubControl::CapturePermit {
                        challenge,
                        permit_ms,
                    },
                )
                .await
            }
        }
    }

    fn media(&self, audience: Audience) -> Media {
        match &self.permit {
            Some(permit) if Instant::now() < permit.until => {
                if audience.viewers > 0 && audience.joins == permit.joins {
                    Media::Relay(permit.joins)
                } else {
                    Media::Drain
                }
            }
            _ => Media::Refuse,
        }
    }
}

async fn current(state: &DaemonState, publisher: &Publisher) -> Option<DateTime<Utc>> {
    time::timeout(EDGE_WAIT, publisher.deadline(state))
        .await
        .ok()?
}

fn permit_time(now: DateTime<Utc>, deadline: DateTime<Utc>, viewers: u32) -> u32 {
    let remaining = (deadline - now).num_milliseconds();
    if viewers == 0 {
        0
    } else {
        u32::try_from(remaining.clamp(0, i64::from(CAPTURE_WINDOW_MS))).unwrap_or_default()
    }
}

async fn send_control(socket: &mut WebSocket, control: HubControl) -> Option<()> {
    let text = serde_json::to_string(&control).ok()?;
    time::timeout(EDGE_WAIT, socket.send(Message::Text(text.into())))
        .await
        .ok()?
        .ok()
}

fn read(
    node: &mut NodeScreen,
    header: &mut Option<ScreenFrame>,
    message: Message,
    media: Media,
) -> Option<Received> {
    match message {
        Message::Text(text) if header.is_none() && text.len() <= MAX_HEADER => {
            match serde_json::from_slice(text.as_bytes()).ok()? {
                NodeText::Frame(frame) => match media {
                    Media::Relay(_) => *header = Some(frame),
                    Media::Drain => {}
                    Media::Refuse => return None,
                },
                NodeText::Control(NodeControl::CapturePermit { challenge }) => {
                    return Some(Received::Permit(challenge));
                }
            }
        }
        Message::Binary(bytes) => {
            let frame = header.take();
            match media {
                Media::Relay(joins) => node
                    .publish(frame, bytes.as_ref().into(), (Instant::now(), joins))
                    .ok()?,
                Media::Drain => {}
                Media::Refuse => return None,
            }
        }
        Message::Ping(_) | Message::Pong(_) => {}
        _ => return None,
    }
    Some(Received::Picture)
}
