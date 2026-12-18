//! `anima daemon`: the metrics daemon that runs on a device and pushes its readings (CMD-002).

pub mod build;
pub mod documents;
pub mod enrol;
pub mod install;
pub mod key;
pub mod need;
pub mod revoke;
pub mod status;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum DaemonCommand {
    /// Enrol this computer and install its daemon after hosted browser approval.
    Install(install::InstallArgs),
    /// Show whether a device's daemon is reporting.
    Status(status::StatusArgs),
    /// Make a one-time code that enrols the daemon on a device.
    Enrol(enrol::EnrolArgs),
    /// Revoke a device's daemon token.
    Revoke(revoke::RevokeArgs),
    /// Say what a device's daemon waits for from a person (keychain), or clear it (none).
    Need(need::NeedArgs),
    /// Show, confirm, rotate or remove the key with which a device's daemon signs.
    #[command(subcommand)]
    Key(key::KeyCommand),
}

impl DaemonCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, an unknown device or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Install(args) => args.run(invocation).await,
            Self::Status(args) => args.run(invocation).await,
            Self::Enrol(args) => args.run(invocation).await,
            Self::Revoke(args) => args.run(invocation).await,
            Self::Need(args) => args.run(invocation).await,
            Self::Key(command) => command.run(invocation).await,
        }
    }
}
