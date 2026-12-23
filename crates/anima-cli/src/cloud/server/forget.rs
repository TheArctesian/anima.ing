use crate::cloud::documents::{CloudServerForget, cloud_server_forget};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Args)]
pub struct ForgetArgs {
    /// The name or ID of the server.
    server: String,
}

impl ForgetArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let server = super::find(&hub, &self.server).await?;
        let variables = cloud_server_forget::Variables { id: server.id };
        let id = (hub.run::<CloudServerForget>(variables).await?).forget_cloud_server;
        invocation.output.data(&id, |_| {
            let mut table = Table::record();
            table.pair("Forgotten", server.name.as_str());
            table.pair("Stays at", server.account.provider.name.as_str());
            table
        })
    }
}
