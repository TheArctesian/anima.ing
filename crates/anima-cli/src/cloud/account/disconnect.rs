use crate::cloud::documents::{CloudDisconnect, cloud_disconnect};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Phrase, Table};

#[derive(Debug, clap::Args)]
pub struct DisconnectArgs {
    /// The ID or exact label of the account.
    account: String,
}

impl DisconnectArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = super::find(&hub, Some(&self.account)).await?;
        invocation.before_question(
            "The hub forgets the credentials and its list of the servers of this account. The servers stay at the provider, which bills them, and in Devices. Anima can then not delete them.",
        );
        invocation.prompter.confirm(
            Phrase::from("Disconnect ")
                .strong(&account.label)
                .plain("?"),
        )?;
        let id = hub
            .run::<CloudDisconnect>(cloud_disconnect::Variables { id: account.id })
            .await?
            .disconnect_cloud_account;
        invocation.output.data(&id, |_| {
            let mut table = Table::record();
            table.pair("Disconnected", account.label.as_str());
            table
        })
    }
}
