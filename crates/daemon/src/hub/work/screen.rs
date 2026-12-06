//! Publish the enrolled node's read-only screen on the K4 device channel.

pub(super) mod upgrade;

use std::{num::NonZeroU32, time::Duration};

use bytes::Bytes;
use daemon_core::wire::DaemonToken;
use futures_util::{SinkExt as _, StreamExt as _};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{Error as SocketError, Message, protocol::WebSocketConfig},
};
use uuid::Uuid;

use crate::hub::{HubClient, TIMEOUT};

const CONTROL_BYTES: usize = 2 * 1024;
const AVCC_BYTES: usize = 4 * 1024 * 1024;
const WRITE_WAIT: Duration = Duration::from_secs(2);

pub(super) trait SocketIo: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> SocketIo for T {}

pub(super) type Stream = WebSocketStream<Box<dyn SocketIo>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum DeviceScreenSocketError {
    #[error("the device screen scope is invalid")]
    Scope,
    #[error("the hub refused the device screen (HTTP {0})")]
    Refused(u16),
    #[error("the local relay could not be authenticated")]
    Peer,
    #[error("the device screen connection failed")]
    Network,
    #[error("the device screen exchange exceeded its time limit")]
    Timeout,
    #[error("the device screen sent invalid protocol data")]
    Protocol,
}

pub struct DeviceScreenSocket {
    stream: Stream,
    usable: bool,
}

impl HubClient {
    /// Opens the read-only publisher for one lease and generation on this enrolled hub.
    ///
    /// # Errors
    /// Refuses an invalid scope, unauthenticated relay, or incomplete protocol handshake.
    pub async fn open_device_screen(
        &self,
        token: &DaemonToken,
        lease: Uuid,
        generation: NonZeroU32,
    ) -> Result<DeviceScreenSocket, DeviceScreenSocketError> {
        if lease.is_nil() || i32::try_from(generation.get()).is_err() {
            return Err(DeviceScreenSocketError::Scope);
        }
        let mut url = self.base.clone();
        url.set_path("/daemon/v3/device-screen");
        url.set_fragment(None);
        url.set_query(None);
        url.query_pairs_mut()
            .append_pair("lease", &lease.to_string())
            .append_pair("generation", &generation.to_string());
        let handshake = upgrade::open(
            self,
            token,
            upgrade::Endpoint {
                url,
                protocol: "anima-device-screen-v1",
                config: config(),
            },
        );
        let stream = timeout(self.timeout.min(TIMEOUT), handshake)
            .await
            .map_err(|_| DeviceScreenSocketError::Timeout)??;
        Ok(DeviceScreenSocket {
            stream,
            usable: true,
        })
    }
}

impl DeviceScreenSocket {
    /// Receives one bounded Hub control message. Closing the channel ends the stream.
    ///
    /// # Errors
    /// Refuses unexpected frame types, oversized controls, or a broken connection.
    pub async fn recv_text(&mut self) -> Result<Option<Bytes>, DeviceScreenSocketError> {
        if !self.usable {
            return Err(DeviceScreenSocketError::Network);
        }
        loop {
            match self.stream.next().await {
                Some(Ok(Message::Text(text))) if text.len() <= CONTROL_BYTES => {
                    return Ok(Some(Bytes::copy_from_slice(text.as_bytes())));
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                None
                | Some(
                    Ok(Message::Close(_))
                    | Err(SocketError::ConnectionClosed | SocketError::AlreadyClosed),
                ) => {
                    self.usable = false;
                    return Ok(None);
                }
                Some(
                    Ok(_)
                    | Err(SocketError::Capacity(_) | SocketError::Protocol(_) | SocketError::Utf8(_)),
                ) => {
                    self.usable = false;
                    return Err(DeviceScreenSocketError::Protocol);
                }
                Some(Err(_)) => {
                    self.usable = false;
                    return Err(DeviceScreenSocketError::Network);
                }
            }
        }
    }

    /// Writes a bounded Node control message.
    ///
    /// # Errors
    /// Refuses oversized data, an interrupted exchange, or a stalled connection.
    pub async fn send_text(&mut self, text: &str) -> Result<(), DeviceScreenSocketError> {
        self.send(Some(control(text)?), None).await
    }

    /// Publishes one AVCC packet with its optional encoded screen observation header.
    ///
    /// # Errors
    /// Refuses oversized data, an interrupted exchange, or a stalled connection.
    pub async fn publish(
        &mut self,
        header: Option<&str>,
        packet: Bytes,
    ) -> Result<(), DeviceScreenSocketError> {
        if packet.is_empty() || packet.len() > AVCC_BYTES {
            return Err(DeviceScreenSocketError::Protocol);
        }
        self.send(header.map(control).transpose()?, Some(packet))
            .await
    }

    async fn send(
        &mut self,
        header: Option<Message>,
        packet: Option<Bytes>,
    ) -> Result<(), DeviceScreenSocketError> {
        if !self.usable {
            return Err(DeviceScreenSocketError::Network);
        }
        // A cancelled write can leave only the header at the relay.
        self.usable = false;
        let write = async {
            if let Some(header) = header {
                self.stream.send(header).await?;
            }
            if let Some(packet) = packet {
                self.stream.send(Message::Binary(packet)).await?;
            }
            Ok::<(), SocketError>(())
        };
        timeout(WRITE_WAIT, write)
            .await
            .map_err(|_| DeviceScreenSocketError::Timeout)?
            .map_err(|_| DeviceScreenSocketError::Network)?;
        self.usable = true;
        Ok(())
    }
}

fn control(text: &str) -> Result<Message, DeviceScreenSocketError> {
    if text.is_empty() || text.len() > CONTROL_BYTES {
        Err(DeviceScreenSocketError::Protocol)
    } else {
        Ok(Message::Text(text.to_owned().into()))
    }
}

fn config() -> WebSocketConfig {
    WebSocketConfig::default()
        .read_buffer_size(CONTROL_BYTES + 64)
        .write_buffer_size(0)
        .max_write_buffer_size(AVCC_BYTES + CONTROL_BYTES + 64)
        .max_message_size(Some(CONTROL_BYTES))
        .max_frame_size(Some(CONTROL_BYTES))
}

#[cfg(test)]
mod tests;
