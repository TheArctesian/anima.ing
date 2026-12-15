//! `anima link`: the devices of the hub's link, their invites, install codes and revocation, and
//! the link's relay (FRN-009, LNK-003, LNK-004, HM-T33, HMD-083). An invite, an install code and a revocation need a login
//! token (D-23).

pub mod android;
pub mod devices;
pub mod documents;
pub mod install;
pub mod invite;
pub mod relay;
pub mod revoke;
mod ssh;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum LinkCommand {
    /// Request an exit for a specific enrolled caller.
    Exit(invite::ExitArgs),
    /// Set up private SSH access on this computer (asks for native administrator approval).
    EnableSsh(ssh::EnableArgs),
    /// Show the devices the link permits: name, fingerprint, path, expiry and open streams.
    Devices(devices::DevicesArgs),
    /// Inspect or change a service on a paired Android node.
    Android(android::AndroidArgs),
    /// Show the relay of the hub's link: its nodes, whether it is the hub's own or shared, and
    /// a move that waits.
    Relay(relay::RelayArgs),
    /// Make a single-use invite for a new device (a login token is needed).
    Invite(invite::InviteArgs),
    /// Make the install code of a computer with no application, for the install script: it
    /// joins the link and enrols the daemon (a login token is needed).
    Install(install::InstallArgs),
    /// Remove a device from the link by its key and close its streams (a login token is needed).
    Revoke(revoke::RevokeArgs),
}

impl LinkCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, a hub with no link or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Exit(args) => args.run(invocation).await,
            Self::EnableSsh(args) => args.run(invocation).await,
            Self::Devices(args) => args.run(invocation).await,
            Self::Android(args) => args.run(invocation).await,
            Self::Relay(args) => args.run(invocation).await,
            Self::Invite(args) => args.run(invocation).await,
            Self::Install(args) => args.run(invocation).await,
            Self::Revoke(args) => args.run(invocation).await,
        }
    }
}
