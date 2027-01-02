//! The accounts whose test runs now (THR-347): one test of an account at a time. The hub keeps them in
//! memory, because no test lives longer than the hub that follows it.

use std::{collections::HashSet, sync::PoisonError};

use super::Link;
use crate::ids::AgentAccountId;

/// The test of one account; the account is free again when this is dropped.
pub struct Checking {
    link: Link,
    account: AgentAccountId,
}

impl Drop for Checking {
    fn drop(&mut self) {
        self.link.checked().remove(&self.account);
    }
}

impl Link {
    fn checked(&self) -> std::sync::MutexGuard<'_, HashSet<AgentAccountId>> {
        self.shared
            .checked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The accounts whose test runs. Take it before a read of the accounts: a test writes its result
    /// before it ends, so an account that is not in here then shows the result of its last test.
    #[must_use]
    pub fn checking(&self) -> HashSet<AgentAccountId> {
        self.checked().clone()
    }

    /// Keeps `account` for one test; `None` while a different test of it runs.
    #[must_use]
    pub fn check(&self, account: AgentAccountId) -> Option<Checking> {
        self.checked().insert(account).then(|| Checking {
            link: self.clone(),
            account,
        })
    }
}
