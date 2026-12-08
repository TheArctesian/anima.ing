//! The jobs program of a machine (task W4 of the projects and builds plan): the one program of
//! Anima that starts a job of the work route (K10). On Linux each job runs in its own rootless
//! container, as the system user of the jobs (PRO-065); on a Mac it runs as the build user, under a
//! sandbox profile (PRO-022, PRO-068). The daemon asks it over a local socket; the program holds no
//! token of Anima and has no way to the hub (PRO-006).
#![cfg(any(target_os = "linux", target_os = "macos"))]

#[cfg(target_os = "linux")]
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub mod attempt;
pub mod folder;
pub mod frame;
#[cfg(target_os = "macos")]
pub mod native;
#[cfg(target_os = "macos")]
pub use native::{Context, attempt};
#[cfg(target_os = "linux")]
pub mod network;
mod output;
#[cfg(target_os = "linux")]
pub mod podman;
pub mod server;
#[cfg(target_os = "linux")]
pub mod settings;
#[cfg(target_os = "linux")]
pub mod sweep;
#[cfg(target_os = "linux")]
pub mod unit;

/// What each attempt reads: the settings, the runtime, the root of the job folders, the request
/// of the network rule and the cgroup of the unit.
#[cfg(target_os = "linux")]
#[derive(Debug)]
pub struct Context {
    pub settings: settings::Settings,
    pub podman: podman::Podman,
    pub root: PathBuf,
    /// The file in which the program asks root for its network rule (R-748).
    pub request: PathBuf,
    /// The cgroup of the unit, whose children have the controllers of the limits.
    pub cgroup: PathBuf,
}
