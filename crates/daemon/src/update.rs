//! The update of this daemon by its hub (ROL-008 to ROL-032, K8 Section 8; task U6-daemon).
//!
//! Two parts of one program, as ROL-015 says. The daemon (`anima-daemon run`) takes the version
//! from the hub's answer, gets the release record and the file from its hub, and only stores the
//! bytes in its own folder ([`fetch`]). The second unit (`anima-daemon update`, run by
//! `anima-daemon-update.service`, started by systemd through a path unit) has no network. It trusts
//! neither the hub nor the daemon: it checks the signed record and the file by itself (ROL-010),
//! replaces the program with one rename (ROL-016), keeps the previous version (ROL-017), checks the
//! new daemon, and rolls it back when the check fails (ROL-030). The decision reads only systemd and
//! its own state on disk ([`trial`]), never the new version, and the second unit runs the last version
//! that passed its check, never the file that it replaces. The measurements are the U3 system-unit
//! record (`docs/research/updates/u3-system-unit.md`).
//!
//! Only Linux system units have the second unit. A user service, a Mac and Anima OS report that they
//! cannot update themselves (ROL-044, AOS-026); on Anima OS the image replaces the daemon.
//!
//! Nothing here writes a token, the bytes of a record, a signature or a program to a log (LOG-007):
//! only versions, fixed cause codes and counts.

#[cfg(target_os = "linux")]
pub mod fetch;
#[cfg(target_os = "linux")]
pub(crate) mod files;
pub mod layout;
#[cfg(target_os = "linux")]
pub mod ledger;
#[cfg(target_os = "linux")]
mod machine;
#[cfg(target_os = "linux")]
pub mod report;
pub mod request;
pub mod trial;
#[cfg(target_os = "linux")]
pub mod unit;
#[cfg(target_os = "linux")]
pub(crate) mod verify;
#[cfg(target_os = "linux")]
mod watch;

// The bootstrap of a legacy daemon (U28) installs the layout of the second unit and checks the new
// daemon with the same keys and the same mark.
#[cfg(target_os = "linux")]
pub(crate) use verify::{CopyError, ReleaseKeys, copy_checked, is_nightly};
#[cfg(target_os = "linux")]
pub(crate) use watch::MARK_FILE;

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// The release version of this program, which `build.rs` sets only for a build with
/// `ANIMA_VERSION` (ROL-051). A build with none never takes an update: it cannot tell a higher
/// version from a lower one (ROL-012).
#[must_use]
pub fn own_version() -> Option<release_record::Version> {
    option_env!("ANIMA_DAEMON_RELEASE").and_then(|text| text.parse().ok())
}
