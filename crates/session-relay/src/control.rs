//! The control stream between the hub and the shown device of a direct session: one JSON object in
//! each line (K4 Section 15.2). `open` holds the credential of the device and `offer` the address of
//! the session, so no type here that holds one has `Debug` (LOG-007).

use std::{collections::BTreeMap, io, net::Ipv4Addr};

use guac_protocol::{ArgValues, Display};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use zeroize::{Zeroize as _, Zeroizing};

use crate::{AskedPicture, Cause, ClientReport, Detail, End, GatewayLag, Policy, TicketHash};

/// The most bytes of one line, with its line end.
pub const MOST_LINE_BYTES: usize = 65_536;
const READ_BYTES: usize = 4096;

/// What the shown device says.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromDevice {
    /// The address of the device for this session: a secret (LNK-008).
    Offer {
        address: Zeroizing<String>,
    },
    /// The client made its request. Its token stays at the device.
    Redeem {
        ticket: TicketHash,
        picture: AskedPicture,
    },
    Opened,
    Client(ClientReport),
    Lag(GatewayLag),
    Ended {
        cause: Cause,
        detail: Detail,
    },
}

impl From<End> for FromDevice {
    fn from(End { cause, detail }: End) -> Self {
        Self::Ended { cause, detail }
    }
}

/// What the hub says.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromHub {
    Open(Box<Open>),
    /// In place of `open`: the HTTP status of the client's request.
    Refuse {
        status: u16,
    },
    End {
        cause: Cause,
    },
}

/// What the gateway of the shown device gets (K4 Section 3). An unknown field does not read, as for
/// [`Policy`].
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Open {
    /// The port of the display server on the shown device. There is no host: it is the device itself.
    pub port: u16,
    pub policy: Policy,
    pub display: View,
    pub timezone: String,
    pub name: String,
    values: BTreeMap<String, Zeroizing<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
}

impl From<Display> for View {
    fn from(Display { width, height, dpi }: Display) -> Self {
        Self { width, height, dpi }
    }
}

impl From<View> for Display {
    fn from(View { width, height, dpi }: View) -> Self {
        Self { width, height, dpi }
    }
}

impl Open {
    #[must_use]
    pub fn new(port: u16, policy: Policy, params: guac_protocol::ConnectParams) -> Self {
        Self {
            port,
            policy,
            display: params.display.into(),
            timezone: params.timezone,
            name: params.name,
            values: params
                .values
                .into_pairs()
                .map(|(name, value)| (name, Zeroizing::new(value)))
                .collect(),
        }
    }

    /// The values for the gateway, with this computer in place of any host the hub gave (K4 Section 15.3).
    #[must_use]
    pub fn values_here(&self) -> ArgValues {
        let mut values: ArgValues = self
            .values
            .iter()
            .map(|(name, value)| (name.clone(), value.to_string()))
            .collect();
        values.set("hostname", Ipv4Addr::LOCALHOST.to_string());
        values.set("port", self.port.to_string());
        values
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LineError {
    #[error("the control stream failed")]
    Lost(#[source] io::Error),
    #[error("a line of the control stream is too long")]
    TooLong,
    /// The fault of the parser can hold a part of the line, so it is not kept (LOG-007).
    #[error("a line of the control stream does not read")]
    Unread,
}

/// The lines of one direction. The bytes that wait are wiped when they are read or dropped.
pub struct Lines<R> {
    from: R,
    waiting: Zeroizing<Vec<u8>>,
}

impl<R: AsyncRead + Unpin> Lines<R> {
    pub fn new(from: R) -> Self {
        // All of it now: a buffer that grows leaves its old bytes behind.
        let waiting = Zeroizing::new(Vec::with_capacity(MOST_LINE_BYTES + READ_BYTES));
        Self { from, waiting }
    }

    /// The next line; `None` when the other side closed after a whole line. Cancel safe.
    ///
    /// # Errors
    /// The stream failed, or the line is too long or does not read.
    pub async fn next<T: DeserializeOwned>(&mut self) -> Result<Option<T>, LineError> {
        loop {
            if let Some(end) = self.waiting.iter().position(|byte| *byte == b'\n') {
                let read = serde_json::from_slice(&self.waiting[..end]);
                self.forget(end + 1);
                return read.map(Some).map_err(|_| LineError::Unread);
            }
            if self.waiting.len() >= MOST_LINE_BYTES {
                return Err(LineError::TooLong);
            }
            let mut piece = Zeroizing::new([0; READ_BYTES]);
            let count = self
                .from
                .read(&mut piece[..])
                .await
                .map_err(LineError::Lost)?;
            if count == 0 {
                return if self.waiting.is_empty() {
                    Ok(None)
                } else {
                    Err(LineError::Unread)
                };
            }
            self.waiting.extend_from_slice(&piece[..count]);
        }
    }

    fn forget(&mut self, count: usize) {
        self.waiting.copy_within(count.., 0);
        let kept = self.waiting.len() - count;
        self.waiting[kept..].zeroize();
        self.waiting.truncate(kept);
    }
}

/// Writes one line. Not cancel safe: a line that is cut ends the stream for the other side.
///
/// # Errors
/// The stream failed, or the line is longer than the other side reads.
pub async fn write_line<W, T>(to: &mut W, line: &T) -> Result<(), LineError>
where
    W: AsyncWrite + Unpin,
    T: Serialize,
{
    let mut wire = Zeroizing::new(serde_json::to_vec(line).map_err(|_| LineError::Unread)?);
    wire.push(b'\n');
    if wire.len() > MOST_LINE_BYTES {
        return Err(LineError::TooLong);
    }
    to.write_all(&wire).await.map_err(LineError::Lost)?;
    to.flush().await.map_err(LineError::Lost)
}
