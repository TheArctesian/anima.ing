//! A separate volatile local owner socket for one exact follow.

use anima_applications_wire::{
    Command, Decision, FollowFrame, MAX_ITEM_BYTES, MAX_REPLY_BYTES, Reply,
};
use serde_json::Value;
use tokio::{net::UnixStream, time};

use super::{CONNECT, Client, Error, frames::read_within, pairing, send};

pub(crate) struct PreparedFollow {
    stream: UnixStream,
    hub: pairing::Hub,
}

impl Client {
    pub(crate) async fn supports_follow(&self) -> bool {
        matches!(
            self.exchange(Command::ProbeFollow, CONNECT).await,
            Ok((_, Reply::FollowAvailable))
        )
    }

    pub(crate) async fn prepare_follow(&self, item: &Value) -> Result<PreparedFollow, Error> {
        if !self.current().await {
            return Err(Error::NotAuthorized);
        }
        let json = serde_json::to_string(item).map_err(|_| Error::Protocol)?;
        if json.len() > MAX_ITEM_BYTES {
            return Err(Error::Protocol);
        }
        let (stream, reply) = self.exchange(Command::Follow { json }, CONNECT).await?;
        if reply != Reply::Ready {
            return Err(Error::NotAuthorized);
        }
        Ok(PreparedFollow {
            stream,
            hub: self.hub.clone(),
        })
    }
}

impl PreparedFollow {
    pub(crate) async fn start(&mut self) -> Result<(), Error> {
        if !self.hub.current().await {
            return Err(Error::NotAuthorized);
        }
        time::timeout(
            CONNECT,
            send(&mut self.stream, &Decision::Start, MAX_REPLY_BYTES),
        )
        .await
        .map_err(|_| Error::Connection)?
    }

    pub(crate) async fn next(&mut self) -> Result<FollowFrame, Error> {
        read_within(&mut self.stream, MAX_REPLY_BYTES).await
    }
}
