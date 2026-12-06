//! The lease-bound operator screen on the hub's existing access listener.

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::Bytes,
    extract::{
        RawQuery, State, WebSocketUpgrade,
        ws::{Message, WebSocket, rejection::WebSocketUpgradeRejection},
    },
    http::{Extensions, StatusCode},
    response::{IntoResponse as _, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use tokio::time::{self, MissedTickBehavior};
use zeroize::Zeroizing;

use super::{
    Binding, PATH, PROTOCOL, Presented, Refused,
    relay::{Scope, Video, Viewer},
};
use crate::{
    clock::Clock,
    fleet::{
        access::{self, Scope as KeyScope, TokenKind},
        device_leases::{self, Caller, Holder, HolderKind, Kind, LeaseScope},
        sessions::{Live, Serving, admission},
    },
};

const RECHECK: Duration = Duration::from_secs(1);
const AUTHORITY_WAIT: Duration = Duration::from_secs(2);
const WRITE_WAIT: Duration = Duration::from_secs(2);
const MAX_VIEWER_MESSAGE: usize = 16 * 1024;

#[derive(Clone)]
struct Access {
    live: Live,
    pool: sqlx::PgPool,
    clock: Arc<dyn Clock>,
}

pub fn router(serving: &Serving) -> Router {
    let state = Access {
        live: serving.live.clone(),
        pool: serving.db.clone(),
        clock: Arc::clone(&serving.clock),
    };
    Router::new().route(PATH, get(open)).with_state(state)
}

async fn open(
    State(state): State<Access>,
    RawQuery(raw): RawQuery,
    extensions: Extensions,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Response {
    let query = Zeroizing::new(raw.unwrap_or_default());
    let (Some(token), Some(client)) = (
        admission::token_in(&query),
        access::client_addr(&extensions),
    ) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let Some((binding, deadline, viewer)) = state
        .admit(Presented {
            token,
            client,
            path: PATH,
        })
        .await
    else {
        return StatusCode::FORBIDDEN.into_response();
    };
    drop(query);

    let Some(upgrade) = upgrade.ok().map(|up| up.protocols([PROTOCOL])) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if upgrade.selected_protocol().is_none() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    upgrade
        .max_message_size(MAX_VIEWER_MESSAGE)
        .max_frame_size(MAX_VIEWER_MESSAGE)
        .on_upgrade(move |socket| viewing(socket, state, (binding, deadline), viewer))
}

impl Access {
    async fn admit(&self, presented: Presented<'_>) -> Option<(Binding, DateTime<Utc>, Viewer)> {
        let mut deadline = None;
        let binding = self
            .live
            .device_screens()
            .redeem(presented, self.clock.as_ref(), async |binding| {
                deadline = self.current(binding).await;
                deadline.is_some()
            })
            .await
            .ok()?;
        let viewer = self.live.device_screen_streams().view(binding).ok()?;
        Some((binding, deadline?, viewer))
    }

    async fn current(&self, binding: Binding) -> Option<DateTime<Utc>> {
        time::timeout(AUTHORITY_WAIT, self.deadline(binding))
            .await
            .ok()?
            .ok()
    }

    async fn deadline(&self, binding: Binding) -> Result<DateTime<Utc>, Refused> {
        let mut transaction = self.pool.begin().await.map_err(|_| Refused)?;
        device_leases::lock_in(&mut transaction, binding.account)
            .await
            .map_err(|_| Refused)?;
        let present = access::lease_token_is_active(
            &mut transaction,
            (binding.account, binding.token, binding.token_kind),
            self.clock.as_ref(),
        )
        .await
        .map_err(|_| Refused)?;
        if !present {
            return Err(Refused);
        }
        let scope = LeaseScope {
            lease: binding.lease,
            generation: i32::try_from(binding.generation.get()).map_err(|_| Refused)?,
        };
        let holder = Holder {
            account: binding.account,
            token: binding.token,
            kind: Caller::kind(binding.token_kind).map_err(|_| Refused)?,
            name: None,
        };
        let caller = Caller::authenticated(holder, KeyScope::Write, true).map_err(|_| Refused)?;
        let ready = device_leases::edit_in(&mut transaction, binding.account, |book| {
            book.ready(&caller, scope, self.clock.now())
        })
        .await
        .map_err(|_| Refused)?;
        transaction.commit().await.map_err(|_| Refused)?;
        let ready = ready.map_err(|_| Refused)?;
        if ready.node != Some(binding.node) {
            return Err(Refused);
        }
        ready.ends_at.ok_or(Refused)
    }
}

/// Authorize an enrolled node to publish the current disposable device screen.
///
/// # Errors
/// The scope, lease holder, ready state or enrolled node is no longer current.
pub async fn node_deadline_in(
    connection: &mut PgConnection,
    scope: Scope,
    clock: &dyn Clock,
) -> Result<DateTime<Utc>, Refused> {
    let lease = LeaseScope {
        lease: scope.lease,
        generation: i32::try_from(scope.generation.get()).map_err(|_| Refused)?,
    };
    let (holder, ready) = device_leases::edit_in(connection, scope.account, |book| {
        let now = clock.now();
        let holder = book.prepare_holder(scope.account, lease, now)?;
        let caller = Caller::authenticated(holder.clone(), KeyScope::Write, true)?;
        let view = book.ready(&caller, lease, now)?;
        Ok((holder, view))
    })
    .await
    .map_err(|_| Refused)?
    .map_err(|_| Refused)?;
    if ready.node != Some(scope.node) || ready.kind == Kind::TestPhone {
        return Err(Refused);
    }
    let kind = match holder.kind {
        HolderKind::Login => TokenKind::Login,
        HolderKind::Browser => TokenKind::Browser,
        HolderKind::ApiKey => TokenKind::ApiKey,
    };
    let active =
        access::lease_token_is_active(connection, (holder.account, holder.token, kind), clock)
            .await
            .map_err(|_| Refused)?;
    ready
        .ends_at
        .filter(|end| active && clock.now() < *end)
        .ok_or(Refused)
}

async fn viewing(
    mut socket: WebSocket,
    state: Access,
    (binding, mut deadline): (Binding, DateTime<Utc>),
    mut viewer: Viewer,
) {
    let mut check = time::interval(RECHECK);
    check.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            biased;
            _ = check.tick() => match state.current(binding).await {
                Some(end) => deadline = end,
                None => {
                    break;
                }
            },
            message = socket.recv() => {
                if !matches!(message, Some(Ok(Message::Ping(_) | Message::Pong(_)))) {
                    break;
                }
            }
            video = viewer.next() => {
                let Ok(video) = video else { break };
                if state.clock.now() >= deadline
                    || !matches!(
                        time::timeout(WRITE_WAIT, send_picture(&mut socket, video)).await,
                        Ok(Some(()))
                    )
                {
                    break;
                }
            }
        }
    }
}

async fn send_picture(socket: &mut WebSocket, video: Video) -> Option<()> {
    if let Some(frame) = video.frame {
        let header = serde_json::to_string(&frame).ok()?;
        socket.send(Message::Text(header.into())).await.ok()?;
    }
    socket
        .send(Message::Binary(Bytes::from_owner(video.bytes)))
        .await
        .ok()
}
