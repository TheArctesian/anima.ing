//! `GET /terminal` (K4 Section 8.1, API-009): every refusal happens before the WebSocket
//! upgrade, with an HTTP status and an empty body.
//! The token is spent before the subprotocol is checked (K4 Section 1).
//!
//! Neither the URI, the query nor the token reaches a log, a span or an error (LOG-007).

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    extract::{RawQuery, State, WebSocketUpgrade, ws::rejection::WebSocketUpgradeRejection},
    http::{Extensions, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use session_relay::{CLIENT_IDLE, offering};
use sqlx::PgPool;
use tokio::sync::oneshot;
use zeroize::Zeroizing;

use crate::{
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::Bus,
        sessions::{
            Live, PendingTicket, Protocol, Serving, admission,
            end::{Records, Unfinished},
            tickets::{RECONNECT, WOKEN_OPENING},
            upgrade::run_session,
        },
        ssh::probe::PROBE_TIMEOUT,
    },
};

/// The terminal tunnel's path (K4 Section 1 `tunnelPath`): SSH's.
const PATH: &str = Protocol::Ssh.tunnel_path();
/// The WebSocket subprotocol the client asks for (K4 Section 8.1).
const SUBPROTOCOL: &str = "anima-terminal";
/// How long the hub waits for the upgrade after it answered, and for the client's first
/// `resize` after the upgrade (K4 Section 8.5).
const CLIENT_WAIT: Duration = Duration::from_secs(10);
/// The hub sends `ping` when it has sent the client nothing for this long (K4 Section 8.4).
const HUB_SILENCE: Duration = Duration::from_secs(5);
/// The longest one write or request to the device may wait (K4 Section 8.5).
const DEVICE_WAIT: Duration = Duration::from_secs(15);

/// The waits of one terminal session (K4 Section 8.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Timing {
    pub(super) opening: Duration,
    /// The whole opening of a ticket whose start sent a Wake-on-LAN packet (K4 Section 1).
    pub(super) woken_opening: Duration,
    pub(super) reconnect: Duration,
    pub(super) upgrade: Duration,
    pub(super) first_size: Duration,
    pub(super) hub_silence: Duration,
    /// Client silence after which the session ends `TIMEOUT`, not counting time the client's
    /// input waits on the device; also the longest one send to the client may take.
    pub(super) client_idle: Duration,
    /// The longest one device write or request with its answer may take before `GATEWAY_ERROR`.
    pub(super) request: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            opening: PROBE_TIMEOUT,
            woken_opening: WOKEN_OPENING,
            reconnect: RECONNECT,
            upgrade: CLIENT_WAIT,
            first_size: CLIENT_WAIT,
            hub_silence: HUB_SILENCE,
            client_idle: CLIENT_IDLE,
            request: DEVICE_WAIT,
        }
    }
}

impl Timing {
    pub(super) const fn opening_of(&self, ticket: &PendingTicket) -> Duration {
        if ticket.wake_sent {
            self.woken_opening
        } else {
            self.opening
        }
    }
}

#[derive(Clone)]
pub(super) struct Terminal {
    pub(super) db: PgPool,
    pub(super) vault: Vault,
    pub(super) bus: Bus,
    pub(super) clock: Arc<dyn Clock>,
    /// The tickets and tunnels, and the target rule for the device's host (R-032).
    pub(super) live: Live,
    pub(super) timing: Timing,
}

/// The `/terminal` route (K3); it needs `access::permitted_networks_layer` (NET-002) and
/// `ConnectInfo<SocketAddr>`, so the client address is known.
pub fn terminal_router(serving: &Serving) -> Router {
    router(Terminal {
        db: serving.db.clone(),
        vault: serving.vault.clone(),
        bus: serving.bus.clone(),
        clock: Arc::clone(&serving.clock),
        live: serving.live.clone(),
        timing: Timing::default(),
    })
}

pub(super) fn router(terminal: Terminal) -> Router {
    Router::new()
        .route(PATH, get(open))
        .with_state(Arc::new(terminal))
}

async fn open(
    State(terminal): State<Arc<Terminal>>,
    RawQuery(query): RawQuery,
    extensions: Extensions,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Response {
    let query = Zeroizing::new(query.unwrap_or_default());
    let now = terminal.clock.now();
    if let Err(status) = admission::swept(&terminal.db, &terminal.live, now).await {
        return status.into_response();
    }
    let request = admission::Request {
        query: &query,
        extensions: &extensions,
        now,
    };
    let redeemed = match admission::redeem(&terminal.live, request, PATH, Protocol::tunnel_path) {
        Ok(redeemed) => redeemed,
        Err(status) => return status.into_response(),
    };
    drop(query);
    let upgrade = offering(upgrade, &[SUBPROTOCOL]);
    let (answer, answered) = oneshot::channel();
    // Not awaited here: dropping this handler must not drop the session (MV-003).
    let records = Records::new(&terminal.db, &terminal.bus, &terminal.clock);
    tokio::spawn(run_session(
        terminal,
        Unfinished::new(records, redeemed),
        upgrade,
        answer,
    ));
    // No answer only when the task stopped before giving one; it still ended the session.
    answered
        .await
        .unwrap_or_else(|_| StatusCode::SERVICE_UNAVAILABLE.into_response())
}
