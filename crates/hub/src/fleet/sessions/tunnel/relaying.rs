//! The Guacamole tunnel's part of the session task (K4 Sections 2 to 5); the shared task
//! (`upgrade::run_session`) owns the ticket from redeem to end.
//!
//! Accepted gap (SEC-002): hyper does not see a client that sends a byte after the request
//! headers and leaves, so the opening carries on until the upgrade never comes.

use axum::extract::ws::{Message, WebSocket};
use guac_protocol::encode;
use session_relay::{Cause, certificate_changed, close, leave_gateway, relay};
use tokio::sync::oneshot;

use super::{
    opening::{self, Opened, Opening},
    route::{Route, Timing},
};
use crate::fleet::sessions::{
    PendingTicket, Tunnel,
    end::End,
    upgrade::{FarSide, send, upgraded},
};

const NOT_GUACAMOLE: &str = "The client did not open the tunnel as a Guacamole WebSocket, so \
                             the hub closed the session.";

impl FarSide for Route {
    type Opening = Opening;
    const NOT_OFFERED: &'static str = NOT_GUACAMOLE;

    async fn open(&self, ticket: &PendingTicket) -> Result<Opening, End> {
        let (session, protocol) = (ticket.session, ticket.protocol);
        opening::open(self, ticket).await.map_err(|not_opened| {
            tracing::warn!(%session, error = %not_opened, "the tunnel did not open");
            End::explained(Cause::GatewayError, not_opened.message(protocol))
        })
    }

    async fn connected(
        &self,
        tunnel: &mut Tunnel,
        opening: Opening,
        socket: oneshot::Receiver<WebSocket>,
    ) -> End {
        connected(self.timing, tunnel, opening, socket).await
    }
}

pub(super) async fn connected(
    timing: Timing,
    tunnel: &mut Tunnel,
    opening: Opening,
    socket: oneshot::Receiver<WebSocket>,
) -> End {
    let client = upgraded(tunnel, socket, timing.handshake).await;
    match (opening, client) {
        (Opening::Gateway(opened), Ok(client)) => relayed(timing, tunnel, *opened, client).await,
        (Opening::Gateway(opened), Err(end)) => {
            // No input reached the gateway yet, so no key is down.
            leave_gateway(opened.connected.into_stream(), &[]).await;
            end
        }
        (Opening::CertificateChanged, Ok(client)) => {
            certificate_mismatch(client, tunnel, timing).await
        }
        (Opening::CertificateChanged, Err(_)) => Cause::ServerCertificateMismatch.into(),
    }
}

async fn relayed(timing: Timing, tunnel: &mut Tunnel, opened: Opened, client: WebSocket) -> End {
    // The port that carries guacd to a computer on the link stays open until the relay ends.
    let Opened {
        connected,
        policy,
        carried: _carried,
        link_address,
    } = opened;
    if let Some(address) = link_address {
        tunnel.through_link(address);
    }
    let relay_timing = session_relay::Timing {
        gateway_silence: timing.gateway_silence,
        client_idle: timing.client_idle,
    };
    let ended = relay(client, (connected, policy), tunnel, relay_timing).await;
    End::relayed(ended, tunnel.signalled())
}

/// Guacd was never reached (K4 Section 5).
async fn certificate_mismatch(mut client: WebSocket, tunnel: &mut Tunnel, timing: Timing) -> End {
    let cause = Cause::ServerCertificateMismatch;
    let changed = Message::Text(encode(&certificate_changed()).into());
    let _ = send(&mut client, changed, tunnel, timing.client_idle).await;
    close(client, None, cause).await;
    cause.into()
}
