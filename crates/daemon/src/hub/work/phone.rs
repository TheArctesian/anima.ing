//! One authenticated operator-selected phone exchange on the enrolled hub.

use daemon_core::{
    phone_selection::{HubReply, MAX_MESSAGE, PATH, PROTOCOL},
    wire::DaemonToken,
};
use futures_util::{SinkExt as _, StreamExt as _};
use serde::Serialize;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Message, protocol::WebSocketConfig};

use super::screen::{Stream, upgrade};
use crate::{
    device_leases::android_phone::PhoneError,
    hub::{HubClient, TIMEOUT},
};

pub(crate) struct SelectionSocket(Stream);

impl HubClient {
    pub(crate) async fn open_phone_selection(
        &self,
        token: &DaemonToken,
    ) -> Result<SelectionSocket, PhoneError> {
        let mut url = self.base.clone();
        url.set_path(PATH);
        url.set_query(None);
        url.set_fragment(None);
        let config = WebSocketConfig::default()
            .read_buffer_size(MAX_MESSAGE + 64)
            .write_buffer_size(0)
            .max_write_buffer_size(MAX_MESSAGE + 64)
            .max_message_size(Some(MAX_MESSAGE))
            .max_frame_size(Some(MAX_MESSAGE));
        let stream = timeout(
            self.timeout.min(TIMEOUT),
            upgrade::open(
                self,
                token,
                upgrade::Endpoint {
                    url,
                    protocol: PROTOCOL,
                    config,
                },
            ),
        )
        .await
        .map_err(|_| PhoneError::Exchange)?
        .map_err(|_| PhoneError::Exchange)?;
        Ok(SelectionSocket(stream))
    }
}

impl SelectionSocket {
    pub(crate) async fn send(&mut self, message: &impl Serialize) -> Result<(), PhoneError> {
        let message = serde_json::to_string(message).map_err(|_| PhoneError::Exchange)?;
        if message.len() > MAX_MESSAGE {
            return Err(PhoneError::Exchange);
        }
        self.0
            .send(Message::Text(message.into()))
            .await
            .map_err(|_| PhoneError::Exchange)
    }

    pub(crate) async fn receive(&mut self) -> Result<HubReply, PhoneError> {
        loop {
            match self.0.next().await {
                Some(Ok(Message::Text(text))) => {
                    return serde_json::from_str(text.as_str()).map_err(|_| PhoneError::Exchange);
                }
                Some(Ok(Message::Ping(_))) => {
                    self.0.flush().await.map_err(|_| PhoneError::Exchange)?;
                }
                Some(Ok(Message::Pong(_))) => {}
                _ => return Err(PhoneError::Exchange),
            }
        }
    }
}

#[cfg(test)]
mod tests;
