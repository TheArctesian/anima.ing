//! `anima cloud server`: servers that the hub makes in the person's own cloud accounts (CVM-030).

mod create;
mod delete;
mod end;
mod list;

pub use create::Order;
pub use end::End;

use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use cloud_servers::CloudServersCloudServers as Server;

use super::documents::{CloudServers, cloud_servers};

#[derive(Debug, clap::Subcommand)]
pub enum ServerCommand {
    /// List the servers that Anima made, and how far each new one is.
    List,
    /// Rent a server on your own bill and add it to your devices.
    Create(create::CreateArgs),
    /// Choose when the hub deletes a server by itself, or keep it.
    End(end::EndArgs),
    /// Delete a server and its disk at the provider, and remove its device.
    Delete(delete::DeleteArgs),
}

impl ServerCommand {
    /// # Errors
    /// [`Failure`] for a refusal of the hub or the provider, or no confirmation.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List => list::run(invocation).await,
            Self::Create(args) => args.run(invocation).await,
            Self::End(args) => args.run(invocation).await,
            Self::Delete(args) => args.run(invocation).await,
        }
    }
}

/// The server with this ID or name.
///
/// # Errors
/// [`Failure::NotFound`] when Anima made none, [`Failure::Usage`] when two accounts have the name.
pub async fn find(hub: &Hub, wanted: &str) -> Result<Server, Failure> {
    let servers = hub.run::<CloudServers>(cloud_servers::Variables).await?;
    let mut fitting =
        (servers.cloud_servers.into_iter()).filter(|one| one.id == wanted || one.name == wanted);
    let hint = Some(Hint::run("anima cloud server list"));
    match (fitting.next(), fitting.next()) {
        (Some(server), None) => Ok(server),
        (None, _) => Err(Failure::NotFound {
            message: format!("Anima made no server {wanted} in the connected accounts."),
            hint,
        }),
        _ => Err(Failure::Usage {
            message: "More than one server has this name. Give the ID of one.".to_owned(),
            hint,
        }),
    }
}
