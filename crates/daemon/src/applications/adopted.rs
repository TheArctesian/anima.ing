//! Read the list of adopted projects from the applications owner (K10 Section 7).
use anima_applications_wire::{
    AdoptedList, Command, MAX_ADOPTED_REPLY_BYTES, MAX_REQUEST_BYTES, Message, Reply, SOCKET,
};
use std::path::Path;
use tokio::time;

use super::{CONNECT, Client, Error, PREPARATION, frames::read_within, root_peer, send};

impl Client {
    /// The projects that the owner of the machine adopted, as the program gives them.
    ///
    /// # Errors
    /// The socket is unavailable, owned by another user, or sent something else.
    pub(crate) async fn adopted(&self) -> Result<AdoptedList, Error> {
        let mut stream = time::timeout(CONNECT, root_peer(Path::new(SOCKET)))
            .await
            .map_err(|_| Error::Connection)??;
        let message = Message {
            origin: self.hub.wire().to_owned(),
            device: self.device.clone(),
            command: Command::Adopted,
        };
        let reply = time::timeout(PREPARATION, async {
            send(&mut stream, &message, MAX_REQUEST_BYTES).await?;
            read_within(&mut stream, MAX_ADOPTED_REPLY_BYTES).await
        })
        .await
        .map_err(|_| Error::Connection)??;
        match reply {
            Reply::Adopted { list } => Ok(list),
            _ => Err(Error::Protocol),
        }
    }
}
