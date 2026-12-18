//! What each batch says about this program: its release version, its commit, its architecture
//! and how it is replaced (R-122, R-897, ROL-051).

use daemon_core::wire::{Batch, DaemonBuild, Updater};

/// The release version, which `build.rs` sets only for a build with `ANIMA_VERSION`. Without it
/// the batch sends no `daemonVersion` and says that the version is unknown, never the crate
/// version (ROL-051).
const RELEASE: Option<&str> = option_env!("ANIMA_DAEMON_RELEASE");

/// The source commit, which `build.rs` sets only for a build with `ANIMA_COMMIT`.
const COMMIT: Option<&str> = option_env!("ANIMA_DAEMON_COMMIT");

/// No release installs the second unit of ROL-015 yet (tasks U6 and U28), so this program
/// cannot update itself; the check of that unit replaces this value when it exists.
const SECOND_UNIT: bool = false;

/// The updater of a machine whose `/etc/os-release` names `distribution` (AOS-030).
pub(super) fn updater(distribution: Option<&str>) -> Updater {
    Updater::of(distribution, SECOND_UNIT)
}

/// `batch`, signed with the build of this program and its release version when it has one.
pub(super) fn signed(batch: Batch, updater: Updater) -> Batch {
    batch.from_daemon(DaemonBuild::of(RELEASE, COMMIT, updater), RELEASE)
}
