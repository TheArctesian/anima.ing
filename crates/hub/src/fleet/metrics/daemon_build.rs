//! The K1 type of the build of a device's daemon (R-897, ROL-051, K8 Section 4).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, SimpleObject};
use daemon_core::wire::{self, Updater};

/// What a device's daemon says about its own program in its last batch (R-897, ROL-051, K8
/// Section 4).
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DaemonBuild {
    /// False when the daemon was built with no release version: its version is unknown.
    pub version_known: bool,
    /// The source commit, 40 lower-case hexadecimal digits; `None` when the build did not know it.
    pub commit: Option<String>,
    pub architecture: String,
    pub updater: DaemonUpdater,
}

/// How the program of a machine is replaced (ROL-015, ROL-044, AOS-030).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Enum)]
pub enum DaemonUpdater {
    /// The second unit of ROL-015 is installed: the daemon can update itself.
    Unit,
    /// No second unit: only a person replaces the program (ROL-044).
    None,
    /// The program is part of the Anima OS image and is replaced with it (AOS-030).
    AnimaOs,
}

impl From<wire::DaemonBuild> for DaemonBuild {
    fn from(sent: wire::DaemonBuild) -> Self {
        Self {
            version_known: sent.version_known,
            commit: sent.commit,
            architecture: sent.architecture,
            updater: match sent.updater.known() {
                Updater::Unit => DaemonUpdater::Unit,
                Updater::AnimaOs => DaemonUpdater::AnimaOs,
                Updater::None | Updater::Unknown => DaemonUpdater::None,
            },
        }
    }
}
