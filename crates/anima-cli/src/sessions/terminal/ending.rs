//! How a terminal session ended, and what `anima ssh` makes of it (K4 Sections 8.4 and 8.6).

use crate::failure::Failure;
use crate::hub::{Code, HubError};

/// K1 `SessionEndReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason {
    Operator,
    RemoteClosed,
    GatewayError,
    AuthFailed,
    HostKeyMismatch,
    ProtocolError,
    Timeout,
    HubShutdown,
    ServerCertificateMismatch,
}

const NAMES: [(&str, EndReason); 9] = [
    ("OPERATOR", EndReason::Operator),
    ("REMOTE_CLOSED", EndReason::RemoteClosed),
    ("GATEWAY_ERROR", EndReason::GatewayError),
    ("AUTH_FAILED", EndReason::AuthFailed),
    ("HOST_KEY_MISMATCH", EndReason::HostKeyMismatch),
    ("PROTOCOL_ERROR", EndReason::ProtocolError),
    ("TIMEOUT", EndReason::Timeout),
    ("HUB_SHUTDOWN", EndReason::HubShutdown),
    (
        "SERVER_CERTIFICATE_MISMATCH",
        EndReason::ServerCertificateMismatch,
    ),
];

impl EndReason {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        NAMES
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, reason)| *reason)
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        NAMES
            .iter()
            .find(|(_, reason)| *reason == self)
            .map_or("", |(name, _)| name)
    }

    /// 1000 and 1011 stand for more than one reason, so they give none (K4 Section 8.6).
    #[must_use]
    pub const fn of_close(code: u16) -> Option<Self> {
        match code {
            1001 => Some(Self::HubShutdown),
            1002 => Some(Self::ProtocolError),
            4001 => Some(Self::HostKeyMismatch),
            4002 => Some(Self::Timeout),
            4003 => Some(Self::ServerCertificateMismatch),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Closed,
    Lost,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub stop: Stop,
    pub said: Option<EndReason>,
    pub close: Option<u16>,
    /// The exit status of a command (K4 Section 8.8); a shell gives none.
    pub exit: Option<u32>,
}

/// # Errors
/// A [`Failure`] for every end the operator did not choose and the shell did not make.
pub fn verdict(recorded: Option<EndReason>, ending: Ending, device: &str) -> Result<(), Failure> {
    if ending.stop == Stop::Lost {
        return Err(unavailable(
            "The connection to the hub was lost; the session is over.",
        ));
    }
    let reason = recorded
        .or(ending.said)
        .or_else(|| ending.close.and_then(EndReason::of_close));
    match reason {
        None | Some(EndReason::Operator | EndReason::RemoteClosed) => Ok(()),
        Some(EndReason::HostKeyMismatch) => Err(Failure::Conflict {
            message: format!(
                "WARNING: the SSH host key of {device} is not the accepted one. Someone may be \
                 intercepting the connection, or the device was reinstalled. No credential was \
                 sent. If you expect the change, check the new key with `anima device test \
                 {device}` and accept it with `anima device trust accept-host-key {device}`."
            ),
        }),
        Some(EndReason::AuthFailed) => Err(refused(
            Code::Internal,
            format!(
                "The device refused the stored SSH credential, or none is stored. Set it with \
                 `anima device credential set ssh {device}`."
            ),
        )),
        Some(EndReason::GatewayError) => Err(unavailable(
            "The hub's SSH connection to the device failed.",
        )),
        Some(EndReason::Timeout) => Err(unavailable("The session timed out.")),
        Some(EndReason::HubShutdown) => Err(unavailable("The hub is shutting down.")),
        Some(EndReason::ProtocolError | EndReason::ServerCertificateMismatch) => Err(refused(
            Code::Internal,
            "The hub ended the session: it could not read this program's messages.".to_owned(),
        )),
    }
}

/// The exit code of `anima ssh DEVICE -- COMMAND` is the command's own. The status that arrived
/// wins over how the connection then ended.
///
/// # Errors
/// [`Failure::Ended`] with the command's status, or 255 when the device gave none; else as
/// [`verdict`].
pub fn command_verdict(
    recorded: Option<EndReason>,
    ending: Ending,
    device: &str,
) -> Result<(), Failure> {
    match ending.exit {
        Some(0) => Ok(()),
        Some(status) => Err(Failure::Ended {
            message: format!("The command on {device} ended with exit status {status}."),
            status: u8::try_from(status).unwrap_or(NO_STATUS),
        }),
        None => {
            verdict(recorded, ending, device)?;
            Err(Failure::Ended {
                message: format!("The command on {device} ended and gave no exit status."),
                status: NO_STATUS,
            })
        }
    }
}

/// As `ssh` exits when it has no exit status to pass on.
const NO_STATUS: u8 = 255;

fn unavailable(message: &str) -> Failure {
    refused(Code::Unavailable, message.to_owned())
}

fn refused(code: Code, message: String) -> Failure {
    Failure::Hub(HubError::Refused {
        code,
        message,
        fields: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn closed(said: Option<EndReason>, close: Option<u16>) -> Ending {
        Ending {
            stop: Stop::Closed,
            said,
            close,
            exit: None,
        }
    }

    fn exit(result: Result<(), Failure>) -> u8 {
        result.err().map_or(0, |failure| failure.exit_code())
    }

    #[test]
    fn k4_8_6_every_reason_name_reads_back() {
        for (name, reason) in NAMES {
            assert_eq!(EndReason::parse(name), Some(reason));
            assert_eq!(reason.as_str(), name);
        }
        assert_eq!(EndReason::parse("operator"), None);
    }

    #[test]
    fn k4_8_6_a_changed_host_key_warns_and_names_the_accept_command() {
        let failure = verdict(None, closed(None, Some(4001)), "web-1").expect_err("refused");
        let message = failure.to_string();
        assert!(message.contains("WARNING"), "{message}");
        assert!(
            message.contains("anima device trust accept-host-key web-1"),
            "{message}"
        );
        assert_ne!(failure.exit_code(), 0);
    }

    #[test]
    fn k4_8_4_the_recorded_reason_wins_then_end_then_the_close_code() {
        let ending = closed(Some(EndReason::GatewayError), Some(1011));
        assert_eq!(exit(verdict(Some(EndReason::RemoteClosed), ending, "d")), 0);
        assert_eq!(exit(verdict(None, ending, "d")), 7);
        assert_eq!(exit(verdict(None, closed(None, Some(4002)), "d")), 7);
        assert_eq!(exit(verdict(None, closed(None, Some(1000)), "d")), 0);
        let auth = closed(Some(EndReason::AuthFailed), Some(1011));
        assert_eq!(exit(verdict(None, auth, "d")), 1);
    }

    #[test]
    fn k4_8_4_a_lost_connection_fails_whatever_the_hub_recorded() {
        let lost = Ending {
            stop: Stop::Lost,
            said: None,
            close: None,
            exit: None,
        };
        assert_eq!(exit(verdict(Some(EndReason::Operator), lost, "d")), 7);
    }

    #[test]
    fn ra_091_a_command_exits_with_its_own_status_and_never_with_success_when_it_gave_none() {
        let with = |exit| Ending {
            exit,
            ..closed(Some(EndReason::RemoteClosed), Some(1000))
        };
        let code = |ending| exit(command_verdict(None, ending, "d"));
        assert_eq!(code(with(Some(0))), 0);
        assert_eq!(code(with(Some(3))), 3);
        assert_eq!(code(with(Some(3_221_225_786))), 255, "a Windows status");
        assert_eq!(code(with(None)), 255);
        assert_eq!(code(closed(Some(EndReason::GatewayError), Some(1011))), 7);
        let lost_after = Ending {
            stop: Stop::Lost,
            ..with(Some(0))
        };
        assert_eq!(code(lost_after), 0, "the command had ended");
    }
}
