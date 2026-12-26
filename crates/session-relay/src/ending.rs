//! Why a session ended, and the close code that the client gets (K4 Section 5, R-032, D-9). Each name
//! also goes over the control stream of a direct session (K4 Section 15.2).

use std::{io, time::Duration};

use serde::{Deserialize, Serialize};

/// The client's idle limit and the longest one send to the client may take (K4 Sections 4 and 8.5).
pub const CLIENT_IDLE: Duration = Duration::from_secs(15);
/// The wait for each peer while closing; it stays well inside `endSession`'s wait for the tunnel (D-10).
pub const CLOSE_WAIT: Duration = Duration::from_secs(2);

/// The first cause wins; the tunnel task records it once (D-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    OperatorClosed,
    RemoteClosed,
    GatewayError,
    AuthFailed,
    HostKeyMismatch,
    ServerCertificateMismatch,
    Timeout,
    HubShutdown,
    /// The client broke the tunnel's protocol (GW-011, K4 Section 8.4, R-039).
    InvalidInstruction,
    /// The VNC server offers no sign-in that uses a user name, and the device record has one
    /// (LVS-008).
    VncUserNameNotUsed,
}

impl Cause {
    /// The close code of the K4 Section 5 row for this cause (R-034).
    #[must_use]
    pub const fn close_code(self) -> u16 {
        match self {
            Self::OperatorClosed | Self::RemoteClosed => 1000,
            Self::HubShutdown => 1001,
            Self::InvalidInstruction => 1002,
            Self::GatewayError | Self::AuthFailed | Self::VncUserNameNotUsed => 1011,
            Self::HostKeyMismatch => 4001,
            Self::Timeout => 4002,
            Self::ServerCertificateMismatch => 4003,
        }
    }
}

/// What the cause alone does not say. The hub has the words for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Detail {
    /// The usual words of the cause.
    Plain,
    /// The session's own end signal: `endSession`, a shutdown or a removed device.
    Signalled,
    ClientStoppedReading,
    GatewayLost,
    GatewayStoppedReading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    pub cause: Cause,
    pub detail: Detail,
}

impl End {
    #[must_use]
    pub const fn detailed(cause: Cause, detail: Detail) -> Self {
        Self { cause, detail }
    }

    pub(crate) const fn signalled(cause: Cause) -> Self {
        Self::detailed(cause, Detail::Signalled)
    }
}

impl From<Cause> for End {
    fn from(cause: Cause) -> Self {
        Self::detailed(cause, Detail::Plain)
    }
}

/// `None` is a write that stalled past its wait.
pub(crate) fn gateway_written(written: Option<&io::Result<()>>) -> Result<(), End> {
    let lost = match written {
        Some(Ok(())) => return Ok(()),
        Some(Err(_)) => Detail::GatewayLost,
        None => Detail::GatewayStoppedReading,
    };
    Err(End::detailed(Cause::GatewayError, lost))
}

/// An oversize or non-UTF-8 message breaks the protocol (R-039); any other error is the client leaving.
#[must_use]
pub fn unreadable(error: axum::Error) -> Cause {
    match error
        .into_inner()
        .downcast::<tungstenite::Error>()
        .as_deref()
    {
        Ok(tungstenite::Error::Capacity(_) | tungstenite::Error::Utf8(_)) => {
            Cause::InvalidInstruction
        }
        _ => Cause::OperatorClosed,
    }
}
