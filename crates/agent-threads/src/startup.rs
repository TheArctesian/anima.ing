//! The fixed local reasons a thread runner is waiting for its holder (TH98, THR-113).

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The runner publishes this diagnostic beside its socket while it retries.
pub const FILE: &str = "runner-startup.json";
pub const MAX_BYTES: u64 = 32;
pub const MAX_AGE: Duration = Duration::from_secs(90);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum StartupIssue {
    #[error(
        "The Code runner needs Keychain access. In the macOS Keychain prompt for the Anima daemon, click Always Allow."
    )]
    KeychainWait,
    #[error(
        "An existing Code holder still owns holder.lock. Finish or save its active sessions before ending the holder. The daemon will retry after it exits."
    )]
    HolderLocked,
}
