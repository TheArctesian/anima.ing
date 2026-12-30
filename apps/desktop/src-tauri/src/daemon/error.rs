//! Daemon install errors as the client sees them: a stable code and fixed text, never the enrolment code, a path or an OS error (LOG-007).

use serde::{Serialize, Serializer, ser::SerializeStruct};
use tauri_plugin_log::log;

use super::{placement::PlacementError, run::RunError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DaemonError {
    #[error("only the main window may install the daemon")]
    Caller,
    #[error("the daemon cannot be installed on this system")]
    Unavailable,
    #[error("this build of the app carries no daemon")]
    NotBundled,
    #[error("an install is already running")]
    Busy,
    #[error("the hub gave a code in a form the daemon does not accept")]
    Code,
    #[error("the hub address is not a plain https origin on port 443")]
    Origin,
    #[error("the app could not find your home folder")]
    NoHome,
    #[cfg_attr(
        windows,
        error("the daemon installation folder or an ancestor can be changed by another user")
    )]
    #[cfg_attr(
        not(windows),
        error(
            "~/.local/bin, or a folder above it, can be changed by other users (through its group, an ACL or as others): run `chmod g-w,o-w` on it, and `setfacl -b` for an ACL"
        )
    )]
    Untrusted,
    #[error("the daemon could not be copied to its installation folder")]
    Copy,
    #[error("the daemon could not enrol with the hub; make a new code and try again")]
    Enrol,
    #[error("the daemon enrolled but did not start; run `anima-daemon install` in a terminal")]
    Install,
    #[error(
        "the daemon has no sign-in it can use, so it does not run; it must enrol with the hub again"
    )]
    SignIn,
    #[error("neither the new daemon nor the one of before started")]
    #[cfg_attr(
        not(unix),
        expect(
            dead_code,
            reason = "only the update of a Unix system puts a copy of before back"
        )
    )]
    Down,
    #[error("the daemon did not take its unit and its token off this computer")]
    Uninstall,
    #[error("the copy of the daemon in its installation folder could not be deleted")]
    Remove,
    #[error("the daemon did not finish in time")]
    TimedOut,
    #[error("the install did not finish")]
    Failed,
    #[error("the new copy of the daemon did not pass its check; the copy of before stays")]
    Unchecked,
    #[error("the new daemon did not answer in time after its start; the copy of before runs again")]
    #[cfg_attr(
        not(unix),
        expect(
            dead_code,
            reason = "only the update of a Unix system starts a new daemon"
        )
    )]
    Unhealthy,
}

impl DaemonError {
    #[cfg(all(test, unix))]
    pub const ALL: [Self; 19] = [
        Self::Caller,
        Self::Unavailable,
        Self::NotBundled,
        Self::Busy,
        Self::Code,
        Self::Origin,
        Self::NoHome,
        Self::Untrusted,
        Self::Copy,
        Self::Enrol,
        Self::Install,
        Self::SignIn,
        Self::Down,
        Self::Uninstall,
        Self::Remove,
        Self::TimedOut,
        Self::Failed,
        Self::Unchecked,
        Self::Unhealthy,
    ];

    /// Stable code the client switches on.
    pub fn code(self) -> &'static str {
        match self {
            Self::Caller => "caller",
            Self::Unavailable => "unavailable",
            Self::NotBundled => "not-bundled",
            Self::Busy => "busy",
            Self::Code => "code",
            Self::Origin => "origin",
            Self::NoHome => "no-home",
            Self::Untrusted => "untrusted",
            Self::Copy => "copy",
            Self::Enrol => "enrol",
            Self::Install => "install",
            Self::SignIn => "sign-in",
            Self::Down => "down",
            Self::Uninstall => "uninstall",
            Self::Remove => "remove",
            Self::TimedOut => "timed-out",
            Self::Failed => "failed",
            Self::Unchecked => "unchecked",
            Self::Unhealthy => "unhealthy",
        }
    }

    pub fn of_placement(error: PlacementError) -> Self {
        match error {
            PlacementError::Untrusted => Self::Untrusted,
            PlacementError::Source => Self::NotBundled,
            PlacementError::Write => Self::Copy,
            PlacementError::Refused => Self::Unchecked,
        }
    }

    /// The log keeps the fixed reason, which `code` alone does not say.
    pub fn of_install(error: RunError) -> Self {
        log::warn!("the daemon install: the step `install` failed: {error}");
        Self::of_run(error, Self::Install)
    }

    pub fn of_run(error: RunError, failed: Self) -> Self {
        match error {
            RunError::TimedOut => Self::TimedOut,
            RunError::NotInstalled(fault) if fault.needs_enrolment() => Self::SignIn,
            RunError::Failed | RunError::NotInstalled(_) => failed,
            RunError::CouldNotStart
            | RunError::Input
            | RunError::Stopped
            | RunError::Unreadable => Self::Failed,
        }
    }
}

/// Serialises as `{ "code": ..., "message": ... }` with the fixed `Display` text.
impl Serialize for DaemonError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("DaemonError", 2)?;
        out.serialize_field("code", self.code())?;
        out.serialize_field("message", &self.to_string())?;
        out.end()
    }
}
