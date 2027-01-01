use std::time::Duration;

use tokio::time::{Instant, sleep};

use super::{Server, end::End, several};
use crate::cloud::account::{self, offer::Offer};
use crate::cloud::documents::{
    CloudServerCreate, CloudServers, cloud_server_create, cloud_servers,
};
use crate::failure::{Failure, Hint};
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::{Phrase, Table};
use cloud_server_create::{
    CloudServerCreateCreateCloudServer as Ordered, CloudServerEndInput, CloudServerSizeInput,
    CreateCloudServerInput,
};
use cloud_servers::CloudServerState;

/// The hub gives up a little earlier.
pub(super) const LONGEST_WAIT: Duration = Duration::from_mins(35);
pub(super) const POLL: Duration = Duration::from_secs(5);

/// A new server, as the hub takes it.
#[derive(Debug, clap::Args)]
pub struct Order {
    /// 1 to 63 small letters, digits and hyphens. The device gets this name too.
    pub name: String,
    /// The ID of a place of `anima cloud account options`.
    #[arg(long)]
    pub location: String,
    /// The ID of an image of that place.
    #[arg(long)]
    pub image: String,
    /// The ID of a type of that place; not for Proxmox.
    #[arg(long = "type", value_name = "TYPE", conflicts_with_all = ["cores", "memory_mb", "disk_gb"])]
    pub kind: Option<String>,
    /// Proxmox only: the processor cores.
    #[arg(long, requires_all = ["memory_mb", "disk_gb"])]
    pub cores: Option<i64>,
    /// Proxmox only: the memory in MB.
    #[arg(long, requires = "cores")]
    pub memory_mb: Option<i64>,
    /// Proxmox only: the disk in GB.
    #[arg(long, requires = "cores")]
    pub disk_gb: Option<i64>,
    /// The ID of an SSH key of the account; give it again for each more.
    #[arg(long = "ssh-key", value_name = "ID")]
    pub ssh_keys: Vec<String>,
    #[command(flatten)]
    pub end: End,
}

#[derive(Debug, clap::Args)]
pub struct CreateArgs {
    #[command(flatten)]
    order: Order,
    /// The ID or exact label of the account; leave it out when there is only one.
    #[arg(long)]
    account: Option<String>,
    /// Make this many servers of the same kind, 1 to 10. They are called NAME-1, NAME-2 and so on.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(i64).range(1..=10))]
    count: i64,
    /// Return after the order. `anima cloud server list` shows how far it is.
    #[arg(long)]
    no_wait: bool,
}

impl Order {
    /// The cores, the memory in MB and the disk in GB, when they are chosen by hand.
    pub(super) fn size(&self) -> Option<(i64, i64, i64)> {
        Some((self.cores?, self.memory_mb?, self.disk_gb?))
    }

    /// Orders the server in the account with this ID.
    ///
    /// # Errors
    /// The refusal of the hub, or of the provider through it.
    pub async fn send(self, hub: &Hub, account: String) -> Result<Ordered, HubError> {
        let size = (self.size()).map(|(cores, memory_mb, disk_gb)| CloudServerSizeInput {
            cores,
            memory_mb,
            disk_gb,
        });
        let end = CloudServerEndInput {
            delete_after_hours: self.end.delete_after_hours,
            idle_minutes: self.end.idle_minutes,
        };
        let input = CreateCloudServerInput {
            account,
            name: self.name,
            location: self.location,
            image: self.image,
            type_: self.kind,
            size,
            ssh_keys: self.ssh_keys,
            end: Some(end),
        };
        let variables = cloud_server_create::Variables { input };
        let answer = hub.run::<CloudServerCreate>(variables).await?;
        Ok(answer.create_cloud_server)
    }

    /// What it is and costs, for the person who pays.
    fn cost(&self, offer: &Offer) -> Result<String, Failure> {
        let Some(kind) = &self.kind else {
            return Ok("on your own hardware".to_owned());
        };
        let size =
            (offer.types.iter().find(|one| one.id == *kind)).ok_or_else(|| Failure::Usage {
                message: format!("{} has no type {kind} now.", self.location),
                hint: Some(Hint::run(format!(
                    "anima cloud account options --location {}",
                    self.location
                ))),
            })?;
        Ok(format!(
            "{} CPU, {} MB memory, {} GB disk: {} before tax",
            size.cores,
            size.memory_mb,
            size.disk_gb,
            offer.price(size)
        ))
    }
}

impl CreateArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = account::find(&hub, self.account.as_deref()).await?;
        if self.count > 1 {
            let account = (account.id, account.provider.name.as_str());
            let order = (self.order, self.count, self.no_wait);
            return several::create(invocation, account, order).await;
        }
        let offer = Offer::read(&hub, &account.id, Some(&self.order.location)).await?;
        invocation.before_question(&format!(
            "{} at {} in {}: {}. {} bills your account until it is deleted.",
            self.order.name,
            account.label,
            self.order.location,
            self.order.cost(&offer)?,
            account.provider.name,
        ));
        (invocation.prompter).confirm(Phrase::from("Make ").strong(&self.order.name).plain("?"))?;
        let ordered = self.order.send(&hub, account.id).await?;
        if self.no_wait {
            return invocation.output.data(&ordered, |ordered| {
                let mut table = Table::record();
                table.pair("Ordered", ordered.name.as_str());
                table.pair("ID", ordered.id.as_str());
                table
            });
        }
        invocation.output.note(&format!(
            "{} is ordered. It usually joins in some minutes.",
            ordered.name
        ));
        let server = joined(&hub, &ordered).await?;
        invocation.output.data(&server, |server| {
            let mut table = Table::record();
            table.pair("Server", server.name.as_str());
            table.pair("ID", server.id.as_str());
            if let Some(device) = &server.device {
                table.pair("Device", device.id.as_str());
            }
            table
        })
    }
}

/// Follows a new server until it is a device.
async fn joined(hub: &Hub, ordered: &Ordered) -> Result<Server, Failure> {
    let end = Instant::now() + LONGEST_WAIT;
    while Instant::now() < end {
        // The hub can be out of reach for a moment; it follows the server without us.
        if let Ok(answer) = hub.run::<CloudServers>(cloud_servers::Variables).await {
            let found = answer
                .cloud_servers
                .into_iter()
                .find(|one| one.id == ordered.id);
            match found {
                Some(server) if server.state == CloudServerState::JOINED => return Ok(server),
                Some(server) if server.state != CloudServerState::FAILED => {}
                other => return Err(ended(&ordered.name, other)),
            }
        }
        sleep(POLL).await;
    }
    Err(Failure::Unavailable {
        message: format!(
            "{} did not join. Look with `anima cloud server list`; the provider bills it until you delete it.",
            ordered.name
        ),
    })
}

fn ended(name: &str, server: Option<Server>) -> Failure {
    let message = match server.and_then(|server| server.fault) {
        Some(fault) => format!(
            "{name} did not become a device: {fault} It can still cost money; delete it with `anima cloud server delete {name}`."
        ),
        None => format!("{name} is no longer in the list of the hub."),
    };
    Failure::Ended { message, status: 1 }
}
