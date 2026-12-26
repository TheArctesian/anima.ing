//! What the hub writes for each cause of an end: the reason of the row, the severity and the words of
//! the event (K4 Sections 5 and 8.6, R-032, D-9). The close code goes with the cause itself.

use session_relay::{Cause, Detail};

use crate::fleet::events::Severity;
use crate::fleet::sessions::{Actor, EndCause, EndReason, Protocol};

#[derive(Debug, PartialEq, Eq)]
pub(in crate::fleet::sessions) struct Sentences {
    ssh: &'static str,
    rdp: &'static str,
    vnc: &'static str,
}

impl Sentences {
    pub(in crate::fleet::sessions) const fn of(&self, protocol: Protocol) -> &'static str {
        match protocol {
            Protocol::Ssh => self.ssh,
            Protocol::Rdp => self.rdp,
            Protocol::Vnc => self.vnc,
        }
    }
}

macro_rules! naming_the_protocol {
    ($before:literal, $after:literal) => {
        &Sentences {
            ssh: concat!($before, "SSH", $after),
            rdp: concat!($before, "RDP", $after),
            vnc: concat!($before, "VNC", $after),
        }
    };
    (same $text:literal) => {
        &Sentences {
            ssh: $text,
            rdp: $text,
            vnc: $text,
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::sessions) enum Words {
    Same(&'static str),
    Named(&'static Sentences),
}

impl Words {
    pub(in crate::fleet::sessions) const fn of(self, protocol: Protocol) -> &'static str {
        match self {
            Self::Same(text) => text,
            Self::Named(named) => named.of(protocol),
        }
    }
}

pub(in crate::fleet::sessions) const CLIENT_STOPPED_READING: &Sentences = naming_the_protocol!(
    "The client stopped reading what the hub sent, so the hub closed the ",
    " session."
);

pub(in crate::fleet::sessions) const CLIENT_LEFT: &Sentences =
    naming_the_protocol!("The client left before the ", " session opened.");

pub(in crate::fleet::sessions) const TASK_STOPPED: &Sentences = naming_the_protocol!(
    "The hub's tunnel stopped unexpectedly and closed the ",
    " session."
);

const GATEWAY_LOST: &str = "The connection to the gateway failed, so the hub closed the session.";
const GATEWAY_STOPPED_READING: &str =
    "The gateway stopped reading what the hub sent, so the hub closed the session.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::sessions) struct Ending {
    pub(in crate::fleet::sessions) reason: EndReason,
    pub(in crate::fleet::sessions) severity: Severity,
}

impl From<Cause> for Ending {
    /// The K4 Section 5 row for this cause (R-034).
    fn from(cause: Cause) -> Self {
        let (reason, severity) = match cause {
            Cause::OperatorClosed => (EndReason::Operator, Severity::Info),
            Cause::RemoteClosed => (EndReason::RemoteClosed, Severity::Info),
            Cause::GatewayError => (EndReason::GatewayError, Severity::Warning),
            Cause::AuthFailed => (EndReason::AuthFailed, Severity::Warning),
            Cause::HostKeyMismatch => (EndReason::HostKeyMismatch, Severity::Error),
            Cause::ServerCertificateMismatch => {
                (EndReason::ServerCertificateMismatch, Severity::Error)
            }
            Cause::Timeout => (EndReason::Timeout, Severity::Info),
            Cause::HubShutdown => (EndReason::HubShutdown, Severity::Info),
            Cause::InvalidInstruction => (EndReason::ProtocolError, Severity::Warning),
            Cause::VncUserNameNotUsed => (EndReason::VncUserNameNotUsed, Severity::Warning),
        };
        Self { reason, severity }
    }
}

/// An end the hub decided is recorded as Hub; `endSession` keeps its request's kind (LOG-014 rule 1).
pub(in crate::fleet::sessions) const fn decided_by_hub(cause: Cause) -> bool {
    !matches!(cause, Cause::OperatorClosed | Cause::RemoteClosed)
}

/// Fixed text: never guacd's words, an address, a value or session content (LOG-007, RA-008).
pub(in crate::fleet::sessions) const fn message(cause: Cause) -> &'static Sentences {
    match cause {
        Cause::OperatorClosed => naming_the_protocol!("The operator closed the ", " session."),
        Cause::RemoteClosed => {
            naming_the_protocol!("The device or the gateway closed the ", " session.")
        }
        Cause::GatewayError => {
            naming_the_protocol!("The gateway reported an error and closed the ", " session.")
        }
        Cause::AuthFailed => naming_the_protocol!("The device refused the ", " sign-in."),
        Cause::HostKeyMismatch => {
            naming_the_protocol!(same
                "The device presented an SSH host key that is not the accepted one, so the \
                 hub closed the session before signing in. Test the connection and check the \
                 new key before accepting it."
            )
        }
        Cause::ServerCertificateMismatch => {
            naming_the_protocol!(same
                "The device presented an RDP server certificate that is not the accepted \
                 one, so the hub closed the session before signing in. Test the connection \
                 and check the new certificate before accepting it."
            )
        }
        Cause::Timeout => naming_the_protocol!(
            "The client sent nothing for too long, so the hub closed the ",
            " session."
        ),
        Cause::HubShutdown => {
            naming_the_protocol!("The hub shut down and closed the ", " session.")
        }
        Cause::InvalidInstruction => naming_the_protocol!(
            "The client sent an instruction the hub does not accept, so the hub closed the ",
            " session."
        ),
        Cause::VncUserNameNotUsed => naming_the_protocol!(same
            "This VNC server does not use a user name. Clear the user name, or use Turn on \
             screen sharing again."
        ),
    }
}

impl From<EndReason> for Cause {
    fn from(reason: EndReason) -> Self {
        match reason {
            EndReason::Operator => Self::OperatorClosed,
            EndReason::RemoteClosed => Self::RemoteClosed,
            EndReason::GatewayError => Self::GatewayError,
            EndReason::AuthFailed => Self::AuthFailed,
            EndReason::HostKeyMismatch => Self::HostKeyMismatch,
            EndReason::ServerCertificateMismatch => Self::ServerCertificateMismatch,
            EndReason::ProtocolError => Self::InvalidInstruction,
            EndReason::Timeout => Self::Timeout,
            EndReason::HubShutdown => Self::HubShutdown,
            EndReason::VncUserNameNotUsed => Self::VncUserNameNotUsed,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet::sessions) struct End {
    pub(in crate::fleet::sessions) cause: Cause,
    pub(in crate::fleet::sessions) by: Option<Actor>,
    pub(in crate::fleet::sessions) message: Words,
}

impl End {
    pub(in crate::fleet::sessions) const fn explained(cause: Cause, message: &'static str) -> Self {
        Self {
            cause,
            by: None,
            message: Words::Same(message),
        }
    }

    pub(in crate::fleet::sessions) const fn worded(
        cause: Cause,
        message: &'static Sentences,
    ) -> Self {
        Self {
            cause,
            by: None,
            message: Words::Named(message),
        }
    }

    /// How a relay ended, in the hub's words. `signal` is the session's own end signal, which names
    /// the operator who asked for the end.
    pub(in crate::fleet::sessions) fn relayed(
        ended: session_relay::End,
        signal: Option<EndCause>,
    ) -> Self {
        let cause = ended.cause;
        match (ended.detail, signal) {
            (Detail::Signalled, Some(signal)) => signal.into(),
            (Detail::Signalled, None) | (Detail::Plain, _) => cause.into(),
            (Detail::ClientStoppedReading, _) => Self::worded(cause, CLIENT_STOPPED_READING),
            (Detail::GatewayLost, _) => Self::explained(cause, GATEWAY_LOST),
            (Detail::GatewayStoppedReading, _) => Self::explained(cause, GATEWAY_STOPPED_READING),
        }
    }
}

impl From<Cause> for End {
    fn from(cause: Cause) -> Self {
        Self::worded(cause, message(cause))
    }
}

impl From<EndCause> for End {
    fn from(signal: EndCause) -> Self {
        let cause = Cause::from(signal.reason);
        Self {
            cause,
            by: signal.by,
            message: Words::Named(message(cause)),
        }
    }
}
