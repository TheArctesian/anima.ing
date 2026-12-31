//! Why `anima-daemon install` did not start the daemon, as its exit status (MET-019, HMD-055).
//! The app reads the status, never the text of the daemon, which can name a path (LOG-007).

/// The numbers are kept: an app reads them from a daemon of a different version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[repr(u8)]
pub enum InstallFault {
    #[error("no sign-in is stored for it")]
    NoSignIn = 81,
    #[error("its stored sign-in has expired")]
    SignInExpired = 82,
    #[error("its stored sign-in does not read")]
    SignInUnreadable = 83,
    #[error("the store of its sign-in did not answer")]
    SignInStore = 84,
    #[error("its folder or its file is not safe to run from")]
    Place = 85,
    #[error("its unit could not be written")]
    Unit = 86,
    #[error("the service manager did not start it")]
    ServiceManager = 87,
}

impl InstallFault {
    const ALL: [Self; 7] = [
        Self::NoSignIn,
        Self::SignInExpired,
        Self::SignInUnreadable,
        Self::SignInStore,
        Self::Place,
        Self::Unit,
        Self::ServiceManager,
    ];

    #[must_use]
    pub const fn status(self) -> u8 {
        self as u8
    }

    /// `None` for a status that names no fault, such as the 1 of an older daemon.
    #[must_use]
    pub fn of_status(status: i32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|fault| i32::from(fault.status()) == status)
    }

    /// Whether only a new enrolment helps: no copy of the daemon starts with this sign-in.
    #[must_use]
    pub const fn needs_enrolment(self) -> bool {
        matches!(
            self,
            Self::NoSignIn | Self::SignInExpired | Self::SignInUnreadable
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmd_055_the_app_reads_each_fault_back_and_an_older_daemon_names_none() {
        for fault in InstallFault::ALL {
            assert_eq!(
                InstallFault::of_status(i32::from(fault.status())),
                Some(fault)
            );
        }
        for status in [0, 1, 2, 75] {
            assert_eq!(InstallFault::of_status(status), None, "{status}");
        }
    }

    #[test]
    fn hmd_055_a_store_that_does_not_answer_is_no_reason_to_enrol_again() {
        assert!(InstallFault::SignInUnreadable.needs_enrolment());
        assert!(!InstallFault::SignInStore.needs_enrolment());
        assert!(!InstallFault::ServiceManager.needs_enrolment());
    }
}
