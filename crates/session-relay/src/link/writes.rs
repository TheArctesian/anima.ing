//! The writes to the gateway, and the end of each side. Every write has a time limit. While the
//! tunnel is open each write also races the end signal, so a peer that stops reading cannot
//! hide an `endSession` or a shutdown: the first cause wins and the audit names who ended
//! the session (D-9). The writes that close the tunnel have a short wait of their own.

use std::time::Duration;

use axum::extract::ws::{CloseFrame, Message, Utf8Bytes, WebSocket};
use futures_util::SinkExt;
use tokio::{
    io::{AsyncWrite, AsyncWriteExt as _},
    time::timeout,
};

use super::Session;
use crate::{
    Cause, End,
    ending::{CLOSE_WAIT, gateway_written},
};

const DISCONNECT: &[u8] = b"10.disconnect;";

/// Writes `wire` to the gateway, unless the session ends first. A write that fails or stalls past
/// `wait` is a gateway error.
pub(super) async fn write_gateway(
    gateway: &mut (impl AsyncWrite + Unpin),
    wire: &[u8],
    session: &mut impl Session,
    wait: Duration,
) -> Result<(), End> {
    tokio::select! {
        cause = session.ended() => Err(End::signalled(cause)),
        written = timeout(wait, gateway.write_all(wire)) => gateway_written(written.ok().as_ref()),
    }
}

/// Sends `releases` (RA-061), tells the gateway that the relay is leaving, then closes the connection.
/// Best effort within [`CLOSE_WAIT`]: the gateway may be gone, and dropping the stream ends its side either way.
pub async fn leave_gateway(mut gateway: impl AsyncWrite + Unpin, releases: &[u8]) {
    let _ = timeout(CLOSE_WAIT, async {
        gateway.write_all(releases).await?;
        gateway.write_all(DISCONNECT).await?;
        gateway.shutdown().await
    })
    .await;
}

/// When the client closed first, the library's echo of its close goes out (RFC 6455 Section 5.5.1).
pub async fn close(mut client: WebSocket, last: Option<Message>, cause: Cause) {
    let frame = CloseFrame {
        code: cause.close_code(),
        reason: Utf8Bytes::default(),
    };
    let _ = timeout(CLOSE_WAIT, async {
        if let Some(last) = last {
            let _ = client.send(last).await;
        }
        let _ = client.send(Message::Close(Some(frame))).await;
        let _ = SinkExt::close(&mut client).await;
        // A finished closing handshake keeps Windows from resetting the socket and losing the close.
        // After a protocol violation the relay waits instead: an oversized frame is never read into memory.
        if cause == Cause::InvalidInstruction {
            tokio::time::sleep(CLOSE_WAIT).await;
        } else {
            while let Some(Ok(message)) = client.recv().await {
                if matches!(message, Message::Close(_)) {
                    break;
                }
            }
        }
    })
    .await;
}
