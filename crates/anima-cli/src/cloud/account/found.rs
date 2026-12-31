use crate::cloud::documents::{CloudFoundServers, cloud_found_servers};
use crate::failure::Failure;
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::{Table, text::enum_name};
pub use cloud_found_servers::CloudFoundServersCloudFoundServers as Found;

#[derive(Debug, clap::Args)]
pub struct ServersArgs {
    /// The label or ID of the account. Leave it out when you have one account.
    account: Option<String>,
}

/// The servers of the account with this ID that are not in Anima.
///
/// # Errors
/// The refusal of the hub, or of the provider through it.
pub async fn read(hub: &Hub, account: String) -> Result<Vec<Found>, HubError> {
    let variables = cloud_found_servers::Variables { account };
    let answer = hub.run::<CloudFoundServers>(variables).await?;
    Ok(answer.cloud_found_servers)
}

impl ServersArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = super::find(&hub, self.account.as_deref()).await?;
        let found = read(&hub, account.id).await?;
        invocation.output.data(&found, |found| {
            let mut table = Table::new(vec![
                "ID", "NAME", "TYPE", "LOCATION", "STATE", "ADDRESS", "DEVICE",
            ]);
            for one in found {
                table.row(vec![
                    one.id.as_str().into(),
                    one.name.as_str().into(),
                    one.type_.as_str().into(),
                    one.location.as_str().into(),
                    enum_name(&one.state).into(),
                    one.address.as_deref().unwrap_or_default().into(),
                    (one.device.as_ref())
                        .map_or("", |device| device.name.as_str())
                        .into(),
                ]);
            }
            table
        })
    }
}
