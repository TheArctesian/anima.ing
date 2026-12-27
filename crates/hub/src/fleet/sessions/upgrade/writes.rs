//! A send races the end signal, so a client that stops reading cannot hide an end (D-9).

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use session_relay::Cause;
use tokio::time::timeout;

use crate::fleet::sessions::{
    Tunnel,
    end::{CLIENT_STOPPED_READING, End},
};

/// A send that stalls past `wait` is a timeout (K4 Sections 4 and 8.5).
pub(in crate::fleet::sessions) async fn send(
    client: &mut WebSocket,
    message: Message,
    tunnel: &mut Tunnel,
    wait: Duration,
) -> Result<(), End> {
    tokio::select! {
        signal = tunnel.ended() => Err(End::from(signal)),
        sent = timeout(wait, client.send(message)) => match sent {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(Cause::OperatorClosed.into()),
            Err(_) => Err(End::worded(Cause::Timeout, CLIENT_STOPPED_READING)),
        },
    }
}
