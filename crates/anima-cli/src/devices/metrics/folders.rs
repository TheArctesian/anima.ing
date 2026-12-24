//! Personal storage measurement preferences (MET-037).
use crate::{failure::Failure, invocation::Invocation, output::Table};
use graphql_client::GraphQLQuery;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/folders.graphql",
    response_derives = "Serialize"
)]
pub struct SetStorageFolders;

#[derive(Debug, clap::Args)]
pub struct Folders {
    /// Device ID from the hub.
    device_id: String,
    /// Folder IDs reported by device metrics --json.
    #[arg(required_unless_present_any=["automatic","off"], conflicts_with_all=["automatic","off"])]
    ids: Vec<String>,
    /// Restore automatic selection.
    #[arg(long, conflicts_with = "off")]
    automatic: bool,
    /// Pause all folder measurements.
    #[arg(long)]
    off: bool,
}

impl Folders {
    /// # Errors
    /// Returns a hub error for a refused selection.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let result = invocation
            .hub()?
            .run::<SetStorageFolders>(set_storage_folders::Variables {
                device_id: self.device_id,
                folder_ids: (!self.automatic).then_some(self.ids),
            })
            .await?;
        invocation.output.data(&result, |_| {
            let mut table = Table::record();
            table.pair("Storage folders", "Saved");
            table
        })
    }
}
