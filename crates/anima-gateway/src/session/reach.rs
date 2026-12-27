//! The connection to the display server: at the address that the hub gives, or, for a direct session,
//! through the link of this computer (K4 Section 15.3).

use std::fmt;
use std::io;
use std::net::SocketAddr;

use serde::Deserialize;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::time::timeout;
use zeroize::Zeroizing;

use super::Settings;

#[derive(Clone, Debug, Default)]
pub enum Reach {
    #[default]
    Address,
    /// The link opens only a port of its own list, on this computer (HMD-049).
    Link(Door),
}

/// `None` when the device cannot be reached in the wait of a step.
pub(super) async fn device(address: SocketAddr, settings: &Settings) -> Option<TcpStream> {
    let connecting = async {
        match &settings.reach {
            Reach::Address => TcpStream::connect(address).await,
            Reach::Link(door) => door.display(address.port()).await,
        }
    };
    let device = timeout(settings.device_wait, connecting).await.ok()?.ok()?;
    // Keys and pointer moves are small: do not hold them back (Nagle).
    let _ = device.set_nodelay(true);
    Some(device)
}

/// What the link writes when it has opened what was asked for. It closes the connection when it has not.
const OPENED: [u8; 3] = *b"ok\n";

/// The port on this computer where the link gives a direct session its connections. The link writes it
/// as the first line of standard input.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Door {
    listen: SocketAddr,
    /// Another program that finds the port does not know it (LOG-007).
    secret: Zeroizing<String>,
}

impl fmt::Debug for Door {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Door")
            .field("listen", &self.listen)
            .finish_non_exhaustive()
    }
}

impl Door {
    /// The connection of the client. It opens when the client has come.
    pub(crate) async fn client(&self) -> io::Result<TcpStream> {
        let request = format!("viewer {}\n", *self.secret);
        self.open(&Zeroizing::new(request)).await
    }

    async fn display(&self, port: u16) -> io::Result<TcpStream> {
        let request = format!("display {} {port}\n", *self.secret);
        self.open(&Zeroizing::new(request)).await
    }

    async fn open(&self, request: &str) -> io::Result<TcpStream> {
        let mut stream = TcpStream::connect(self.listen).await?;
        stream.set_nodelay(true)?;
        stream.write_all(request.as_bytes()).await?;
        let mut answer = [0; OPENED.len()];
        stream.read_exact(&mut answer).await?;
        if answer == OPENED {
            Ok(stream)
        } else {
            Err(io::ErrorKind::InvalidData.into())
        }
    }
}
