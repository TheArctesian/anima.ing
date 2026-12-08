//! Whether systemd starts the applications service again after `serve` failed (OS3-R16).
//!
//! The unit restarts on exit status 75 and stays down on 78. A fault of Docker, storage or the
//! listener can pass, so it restarts; a refused configuration or trust check cannot be repaired
//! by a restart.
use super::Error;
use crate::{start::StartRefusal, startup};

/// `EX_TEMPFAIL`: start again after `RestartSec`.
pub const TEMPORARY: u8 = 75;
/// `EX_CONFIG`: the installation must change first.
pub const CONFIGURATION: u8 = 78;

/// The exit status of a failed `serve`.
#[must_use]
pub fn exit_status(error: &Error) -> u8 {
    let temporary = match error {
        Error::Storage(_) | Error::Listener(_) => true,
        Error::Startup(error) => matches!(
            error,
            startup::Error::Io(_)
                | startup::Error::Version
                | startup::Error::Execution(_)
                | startup::Error::Refused(StartRefusal::NotASocket)
        ),
    };
    if temporary { TEMPORARY } else { CONFIGURATION }
}

#[cfg(test)]
mod tests {
    use super::{CONFIGURATION, TEMPORARY, exit_status};
    use crate::{control::Error, execution::Fault, start::StartRefusal, startup};
    use std::io::ErrorKind;

    #[test]
    fn os3_r16_a_start_failure_that_can_pass_restarts_the_service() {
        for error in [
            Error::Startup(startup::Error::Execution(Fault::LimitSeconds)),
            Error::Startup(startup::Error::Version),
            Error::Startup(startup::Error::Io(ErrorKind::NotFound)),
            Error::Startup(startup::Error::Refused(StartRefusal::NotASocket)),
            Error::Storage(Fault::Storage(ErrorKind::WouldBlock)),
            Error::Listener(ErrorKind::AddrInUse),
        ] {
            assert_eq!(exit_status(&error), TEMPORARY, "{error}");
        }
    }

    #[test]
    fn os3_r16_a_refused_configuration_does_not_restart_in_a_loop() {
        for error in [
            Error::Startup(startup::Error::UntrustedPath),
            Error::Startup(startup::Error::InstalledSocket),
            Error::Startup(startup::Error::Refused(StartRefusal::SocketOwner)),
        ] {
            assert_eq!(exit_status(&error), CONFIGURATION, "{error}");
        }
    }
}
