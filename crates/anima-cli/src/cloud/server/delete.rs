use crate::cloud::documents::{CloudServerDelete, cloud_server_delete};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Args)]
pub struct DeleteArgs {
    /// The name or ID of the server.
    server: String,
    /// Its exact name, to confirm without a question. `--yes` does not confirm this.
    #[arg(long, value_name = "NAME")]
    confirm: Option<String>,
}

impl DeleteArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let server = super::find(&hub, &self.server).await?;
        let confirm = if let Some(name) = self.confirm {
            name
        } else {
            invocation.before_question(&format!(
                "{} deletes {} with its disk. It cannot be undone. Snapshots and backups at the provider stay.",
                server.account.provider.name, server.name
            ));
            let question = format!("Type {} to delete it", server.name);
            invocation.prompter.ask(&question, "--confirm")?
        };
        if confirm != server.name {
            return Err(Failure::Declined);
        }
        let id = hub
            .run::<CloudServerDelete>(cloud_server_delete::Variables {
                id: server.id,
                confirm,
            })
            .await?
            .delete_cloud_server;
        invocation.output.data(&id, |_| {
            let mut table = Table::record();
            table.pair("Deleted", server.name.as_str());
            table
        })
    }
}
