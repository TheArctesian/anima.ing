//! The runner's local diagnostic while an authenticated holder connection is pending.

use std::{fs, io, path::Path};

use agent_threads::startup::{FILE, StartupIssue};

use super::LinkError;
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
        self.publish(issue(error));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_only_known_reasons_and_clears_them_when_the_retry_ends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let startup = Startup::new(dir.path());
        startup.failed(&io::Error::other(TokenStoreError::KeychainWaits).into());
        assert_eq!(fs::read_to_string(&path).unwrap(), "\"keychain_wait\"");

        startup.failed(&io::Error::from(io::ErrorKind::WouldBlock).into());
        assert!(!path.exists());

        startup.failed(&io::Error::other(StartupIssue::HolderLocked).into());
        assert_eq!(fs::read_to_string(&path).unwrap(), "\"holder_locked\"");
        drop(startup);
        assert!(!path.exists());
    }
}
