//! `anima cloud account`: the person's own cloud accounts, whose credentials the hub keeps sealed
//! (CVM-030). No MCP tool connects or disconnects one (MCP-004).

mod connect;
mod disconnect;
pub mod found;
mod limit;
mod list;
pub mod offer;
mod setup;

use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use cloud_accounts::CloudAccountsCloudAccounts as Account;

use super::documents::{CloudAccounts, cloud_accounts};

#[derive(Debug, clap::Subcommand)]
pub enum AccountCommand {
    /// List the connected cloud accounts.
    List,
    /// Connect an account at Hetzner, Digital Ocean, Vultr, AWS, OVH or Proxmox.
    Connect(connect::ConnectArgs),
    /// Show what an account can make now: places, types, prices, images and SSH keys.
    Options(offer::OptionsArgs),
    /// List the servers that an account has and Anima does not know.
    Servers(found::ServersArgs),
    /// Set or remove the most that an account may cost in a month and its most servers.
    Limit(limit::LimitArgs),
    /// Forget an account and its credentials. Its servers stay at the provider.
    Disconnect(disconnect::DisconnectArgs),
}

impl AccountCommand {
    /// # Errors
    /// [`Failure`] for a refusal of the hub or the provider, or no confirmation.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List => list::run(invocation).await,
            Self::Connect(args) => args.run(invocation).await,
            Self::Options(args) => args.run(invocation).await,
            Self::Limit(args) => args.run(invocation).await,
            Self::Servers(args) => args.run(invocation).await,
            Self::Disconnect(args) => args.run(invocation).await,
        }
    }
}

/// The account with this ID or exact label; with neither, the only one.
///
/// # Errors
/// [`Failure::NotFound`] when none fits, [`Failure::Usage`] when more than one does.
pub async fn find(hub: &Hub, wanted: Option<&str>) -> Result<Account, Failure> {
    let accounts = hub.run::<CloudAccounts>(cloud_accounts::Variables).await?;
    let mut fitting = (accounts.cloud_accounts.into_iter())
        .filter(|one| wanted.is_none_or(|text| one.id == text || one.label == text));
    let hint = Some(Hint::run("anima cloud account list"));
    match (fitting.next(), fitting.next()) {
        (Some(account), None) => Ok(account),
        (None, _) => Err(Failure::NotFound {
            message: "No connected cloud account fits.".to_owned(),
            hint,
        }),
        _ => Err(Failure::Usage {
            message: "More than one cloud account fits. Give the ID of one.".to_owned(),
            hint,
        }),
    }
}
