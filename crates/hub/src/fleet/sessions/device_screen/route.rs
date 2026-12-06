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
    relay::{Scope, Video},
};
use crate::{
    clock::Clock,
    fleet::{
        access::{self, Scope as KeyScope, TokenKind},
        device_leases::{self, Caller, Holder, HolderKind, Kind, LeaseScope, View},
        sessions::{Live, Serving, admission},
    },
    ids::{DeviceId, OperatorId, TokenId},
};

const RECHECK: Duration = Duration::from_secs(1);
const AUTHORITY_WAIT: Duration = Duration::from_secs(2);
const WRITE_WAIT: Duration = Duration::from_millis(500);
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
    let Some(binding) = state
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
        .on_upgrade(move |socket| viewing(socket, state, binding))
}

impl Access {
    async fn admit(&self, presented: Presented<'_>) -> Option<Binding> {
        self.live
            .device_screens()
            .redeem(presented, self.clock.as_ref(), async |binding| {
                self.current(binding).await.is_some()
            })
            .await
            .ok()
    }

    async fn current(&self, binding: Binding) -> Option<DateTime<Utc>> {
        time::timeout(AUTHORITY_WAIT, self.deadline(binding))
            .await
            .ok()?
            .ok()
    }

    async fn deadline(&self, binding: Binding) -> Result<DateTime<Utc>, Refused> {
        let (caller, scope) = viewer_scope(binding)?;
        let mut transaction = self.pool.begin().await.map_err(|_| Refused)?;
        device_leases::lock_in(&mut transaction, binding.account)
            .await
            .map_err(|_| Refused)?;
        let clock = self.clock.as_ref();
        let viewer = check_token(&mut transaction, token_grant(caller.holder()), clock).await?;
        let lease = device_leases::edit_in(&mut transaction, binding.account, |book| {
            let now = clock.now();
            let ready = book.ready(&caller, scope, now)?;
            let holder = book.prepare_holder(binding.account, scope, now)?;
            Ok((holder, ready))
        })
        .await
        .map_err(|_| Refused)?;
        let deadline = match lease {
            Ok(lease) => self.clip(&mut transaction, binding, lease, viewer).await,
            Err(_) => Err(Refused),
        };
        // A domain refusal can have recorded an observed lapse.
        transaction.commit().await.map_err(|_| Refused)?;
        deadline
    }

    async fn locked_deadline(
        &self,
        connection: &mut PgConnection,
        binding: Binding,
    ) -> Result<DateTime<Utc>, Refused> {
        let (caller, scope) = viewer_scope(binding)?;
        let lease = device_leases::ready_in(connection, &caller, scope, || self.clock.now())
            .await
            .map_err(|_| Refused)?
            .map_err(|_| Refused)?;
        let viewer = check_token(
            connection,
            token_grant(caller.holder()),
            self.clock.as_ref(),
        )
        .await?;
        self.clip(connection, binding, lease, viewer).await
    }

    async fn clip(
        &self,
        connection: &mut PgConnection,
        binding: Binding,
        (holder, ready): (Holder, View),
        viewer: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, Refused> {
        let clock = self.clock.as_ref();
        let end = screen_end(ready, binding.node)?.min(viewer);
        let end = if holder.token == binding.token {
            end
        } else {
            end.min(check_token(connection, token_grant(&holder), clock).await?)
        };
        (clock.now() < end).then_some(end).ok_or(Refused)
    }

    async fn forward(&self, socket: &mut WebSocket, binding: Binding, video: Video) -> Option<()> {
        let mut transaction = self.pool.begin().await.ok()?;
        let left = self
            .locked_deadline(&mut transaction, binding)
            .await
            .ok()
            .and_then(|end| (end - self.clock.now()).to_std().ok())
            .filter(|left| !left.is_zero());
        if let Some(left) = left {
            // Order this bounded write before committed Return or revocation on either token.
            let sent = time::timeout(WRITE_WAIT.min(left), send_picture(socket, video)).await;
            transaction.commit().await.ok()?;
            if sent.is_ok() || left > WRITE_WAIT {
                return sent.ok().flatten();
            }
        } else {
            transaction.rollback().await.ok()?;
        }
        // Release the shared lock before the ordinary authority check can record a lapse.
        let _ = self.deadline(binding).await;
        None
    }
}

fn viewer_scope(binding: Binding) -> Result<(Caller, LeaseScope), Refused> {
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
    Ok((caller, scope))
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
    let end = screen_end(ready, scope.node)?
        .min(check_token(connection, token_grant(&holder), clock).await?);
    (clock.now() < end).then_some(end).ok_or(Refused)
}

fn screen_end(view: View, node: DeviceId) -> Result<DateTime<Utc>, Refused> {
    if view.node != Some(node) || view.kind == Kind::TestPhone {
        return Err(Refused);
    }
    view.ends_at.ok_or(Refused)
}

fn token_grant(holder: &Holder) -> (OperatorId, TokenId, TokenKind) {
    let kind = match holder.kind {
        HolderKind::Login => TokenKind::Login,
        HolderKind::Browser => TokenKind::Browser,
        HolderKind::ApiKey => TokenKind::ApiKey,
    };
    (holder.account, holder.token, kind)
}

async fn check_token(
    connection: &mut PgConnection,
    grant: (OperatorId, TokenId, TokenKind),
    clock: &dyn Clock,
) -> Result<DateTime<Utc>, Refused> {
    access::lease_token_deadline(connection, grant, clock)
        .await
        .map_err(|_| Refused)?
        .ok_or(Refused)
}

async fn viewing(mut socket: WebSocket, state: Access, binding: Binding) {
    if state.current(binding).await.is_none() {
        return;
    }
    let Ok(mut viewer) = state.live.device_screen_streams().view(binding) else {
        return;
    };
    let mut check = time::interval_at(time::Instant::now() + RECHECK, RECHECK);
    check.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            biased;
            _ = check.tick() => if state.current(binding).await.is_none() { break },
            message = socket.recv() => {
                if !matches!(message, Some(Ok(Message::Ping(_) | Message::Pong(_)))) {
                    break;
                }
            }
            video = viewer.next() => {
                let Ok(video) = video else { break };
                if !matches!(
                    time::timeout(AUTHORITY_WAIT, state.forward(&mut socket, binding, video)).await,
                    Ok(Some(()))
                ) {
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
