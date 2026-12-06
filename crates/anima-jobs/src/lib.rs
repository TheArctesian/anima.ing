//! The jobs program of a machine (task W4 of the projects and builds plan): the one program of
//! Anima that starts a job of the work route (K10). On Linux each job runs in its own rootless
//! container, as the system user of the jobs (PRO-065); on a Mac it runs as the build user, under a
//! sandbox profile (PRO-022, PRO-068). The daemon asks it over a local socket; the program holds no
//! token of Anima and has no way to the hub (PRO-006).
#![cfg(any(target_os = "linux", target_os = "macos"))]

#[cfg(target_os = "linux")]
pub mod attempt;
pub mod folder;
pub mod frame;
#[cfg(target_os = "macos")]
pub mod native;
#[cfg(target_os = "macos")]
pub use native::{Context, attempt};
mod output;
#[cfg(target_os = "linux")]
pub mod podman;
#[cfg(target_os = "linux")]
pub mod probe;
pub mod server;
#[cfg(target_os = "linux")]
pub mod settings;
#[cfg(target_os = "linux")]
pub mod sweep;

/// What each attempt reads: the settings, the runtime and the root of the job folders.
#[cfg(target_os = "linux")]
#[derive(Debug)]
pub struct Context {
    pub settings: settings::Settings,
    pub podman: podman::Podman,
    pub root: std::path::PathBuf,
}
