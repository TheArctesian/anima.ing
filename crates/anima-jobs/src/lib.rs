//! The jobs program of a machine (task W4 of the projects and builds plan): the one program of
//! Anima that starts a job of the work route (K10), each in its own rootless container, as the
//! system user of the jobs (PRO-065). The daemon asks it over a local socket; the program holds no
//! token of Anima and has no way to the hub (PRO-006).
#![cfg(target_os = "linux")]

use std::path::PathBuf;

pub mod attempt;
pub mod folder;
pub mod frame;
pub mod network;
mod output;
pub mod podman;
pub mod server;
pub mod settings;
pub mod sweep;
pub mod unit;

/// What each attempt reads: the settings, the runtime, the root of the job folders, the request
/// of the network rule and the cgroup of the unit.
#[derive(Debug)]
pub struct Context {
    pub settings: settings::Settings,
    pub podman: podman::Podman,
    pub root: PathBuf,
    /// The file in which the program asks root for its network rule (R-NEW-jobspublic).
    pub request: PathBuf,
    /// The cgroup of the unit, whose children have the controllers of the limits.
    pub cgroup: PathBuf,
}
