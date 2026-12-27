//! The one HTTP request of the client of a direct session (K4 Sections 2 and 15.1). It is answered
//! only when the hub has decided.

use std::sync::Arc;

use axum::Router;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::{RawQuery, State, WebSocketUpgrade};
use axum::http::header::CONNECTION;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::map_response;
use axum::response::{IntoResponse as _, Response};
use axum::routing::get;
use hyper::server::conn::http1;
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use session_relay::{AskedPicture, TicketHash, asked, token_in};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use zeroize::Zeroizing;

use crate::session::Door;

/// The tunnel's path (K4 Section 1 `tunnelPath` of RDP and VNC).
const PATH: &str = "/tunnel";

pub(super) struct Request {
    pub(super) ticket: TicketHash,
    pub(super) picture: AskedPicture,
    pub(super) upgrade: WebSocketUpgrade,
    /// Closed when the client has left.
    pub(super) answer: oneshot::Sender<Response>,
}

pub(super) struct Came {
    pub(super) asked: Request,
    /// Done when the answer has gone to the client.
    pub(super) sent: JoinHandle<()>,
}

/// Waits for the client and for its request. `None` when the client left, or asked for no tunnel.
pub(super) async fn first(door: &Door) -> Option<Came> {
    let client = door.client().await.ok()?;
    let (found, mut requests) = mpsc::channel(1);
    let router = Router::new()
        .route(PATH, get(tunnel))
        .layer(map_response(one_request))
        .with_state(Arc::new(found));
    let sent = tokio::spawn(async move {
        let served = http1::Builder::new()
            .serve_connection(TokioIo::new(client), TowerToHyperService::new(router))
            .with_upgrades();
        // A client that leaves is seen as the request handler dropped.
        let _ = served.await;
    });
    let asked = requests.recv().await?;
    Some(Came { asked, sent })
}

/// A refused client gets no second request on its connection: it needs a new session.
async fn one_request(mut response: Response) -> Response {
    if response.status() != StatusCode::SWITCHING_PROTOCOLS {
        let close = HeaderValue::from_static("close");
        response.headers_mut().insert(CONNECTION, close);
    }
    response
}

/// Neither the query nor the token reaches a log or the hub (LOG-007). A request that cannot become a
/// tunnel is refused here, whatever its token is, so it does not spend the ticket.
async fn tunnel(
    State(found): State<Arc<mpsc::Sender<Request>>>,
    RawQuery(query): RawQuery,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Response {
    let query = Zeroizing::new(query.unwrap_or_default());
    let (picture, upgrade) = asked(&query, upgrade);
    let Some(upgrade) = upgrade else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(ticket) = token_in(&query).and_then(TicketHash::of) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let (answer, answered) = oneshot::channel();
    let request = Request {
        ticket,
        picture,
        upgrade,
        answer,
    };
    let status = if found.try_send(request).is_err() {
        StatusCode::FORBIDDEN
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    answered.await.unwrap_or_else(|_| status.into_response())
}
