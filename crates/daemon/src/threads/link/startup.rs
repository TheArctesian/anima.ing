//! The runner's local diagnostic while an authenticated holder connection is pending.

use std::{fs, io, path::Path};

use agent_threads::startup::{FILE, StartupIssue};

use super::{HolderLink, LinkError};
use crate::config::private_file;
use crate::token_store::TokenStoreError;

pub(super) struct Startup<'a>(&'a Path);

impl<'a> Startup<'a> {
    pub(super) fn new(dir: &'a Path) -> Self {
        let startup = Self(dir);
        startup.publish(None);
        startup
    }

    pub(super) fn failed(&self, error: &LinkError) {
        // An unclassified retry preserves the age of the last confirmed status.
        if let Some(issue) = issue(error) {
            self.publish(Some(issue));
        }
    }

    fn publish(&self, issue: Option<StartupIssue>) {
        let result = match issue {
            Some(issue) => serde_json::to_vec(&issue)
                .map_err(io::Error::other)
                .and_then(|bytes| {
                    private_file::write(self.0, FILE, &bytes).map_err(io::Error::other)
                }),
            None => match fs::remove_file(self.0.join(FILE)) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                removed => removed,
            },
        };
        if let Err(error) = result {
            tracing::debug!(kind = ?error.kind(), "the local Code runner startup status could not be updated");
        }
    }
}

impl Drop for Startup<'_> {
    fn drop(&mut self) {
        self.publish(None);
    }
}

fn issue(error: &LinkError) -> Option<StartupIssue> {
    let LinkError::Io(error) = error else {
        return None;
    };
    let reason = error.get_ref()?;
    if matches!(
        reason.downcast_ref::<TokenStoreError>(),
        Some(TokenStoreError::KeychainWaits)
    ) {
        return Some(StartupIssue::KeychainWait);
    }
    reason.downcast_ref::<StartupIssue>().copied()
}

/// Stop a bootstrap attempt when the existing Keychain call still needs the operator.
pub(super) fn connection_attempt(
    attempted: Result<HolderLink, LinkError>,
) -> Result<Option<HolderLink>, LinkError> {
    match attempted {
        Ok(link) => Ok(Some(link)),
        Err(error) if issue(&error) == Some(StartupIssue::KeychainWait) => Err(error),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn unknown_retries_preserve_confirmed_status_until_a_known_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let startup = Startup::new(dir.path());
        let blocked =
            connection_attempt(Err(io::Error::other(TokenStoreError::KeychainWaits).into()));
        let Err(blocked) = blocked else {
            panic!("waiting for Keychain must end the bootstrap attempt");
        };
        startup.failed(&blocked);
        assert_eq!(fs::read_to_string(&path).unwrap(), "\"keychain_wait\"");

        let unavailable = || {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "holder channel credential unavailable",
            )
            .into()
        };
        assert!(matches!(connection_attempt(Err(unavailable())), Ok(None)));
        let observed = UNIX_EPOCH + Duration::from_secs(1);
        fs::File::open(&path)
            .unwrap()
            .set_modified(observed)
            .unwrap();
        startup.failed(&unavailable());
        assert_eq!(fs::read_to_string(&path).unwrap(), "\"keychain_wait\"");
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), observed);

        startup.failed(&io::Error::other(StartupIssue::HolderLocked).into());
        assert_eq!(fs::read_to_string(&path).unwrap(), "\"holder_locked\"");
        drop(startup);
        assert!(!path.exists());
    }
}
