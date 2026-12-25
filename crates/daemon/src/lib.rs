//! The Anima push daemon: it pushes this computer's metrics to the hub (MET-011 to MET-020,
//! `contracts/daemon-push.md`).

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod applications;
#[cfg(target_os = "linux")]
pub mod bootstrap;
pub mod cli;
pub mod config;
pub mod device_key;
pub mod device_leases;
pub mod hub;
pub mod keep_awake;
pub mod keychain_wait;
pub mod keys;
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
pub mod linux_role;
#[cfg(unix)]
pub mod model;
pub mod push;
pub mod readers;
pub mod remote_code;
pub mod report;
pub mod runtime;
pub mod sampling;
#[cfg(target_os = "linux")]
pub mod screen_sharing;
pub mod sign_ins;
#[cfg(unix)]
pub mod threads;
pub mod token_store;
#[cfg_attr(windows, path = "units/windows.rs")]
pub mod units;
pub mod update;

#[cfg(test)]
mod test_links;
pub use daemon_core::work;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod work_machine;
pub mod work_switch;

#[cfg(target_os = "linux")]
pub mod workspace_auth;

#[cfg(target_os = "linux")]
pub mod source_artifact;

pub mod provider_install;
#[cfg(target_os = "linux")]
pub mod source_work;
