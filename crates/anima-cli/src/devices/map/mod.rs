//! Shared device map. The personal read is not exposed to MCP.
use crate::{
    failure::Failure,
    hub::scalars::DateTime,
    invocation::Invocation,
    output::{Cell, Table},
};
use graphql_client::GraphQLQuery;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/map.graphql",
    response_derives = "Serialize"
)]
pub struct DeviceMap;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/map.graphql",
    response_derives = "Serialize"
)]
pub struct SetDeviceGroup;

#[derive(Debug, clap::Args)]
pub struct Group {
    /// Enrolled device IDs.
    #[arg(required = true)]
    device_ids: Vec<String>,
    /// Group name. Omit to restore automatic grouping.
    #[arg(long, conflicts_with = "separate")]
    name: Option<String>,
    /// Keep each selected device separate.
    #[arg(long)]
    separate: bool,
}

impl Group {
    /// # Errors
    /// Returns the hub refusal if any device cannot be changed.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let name = if self.separate {
            Some(String::new())
        } else {
            self.name
        };
        let answer = invocation
            .hub()?
            .run::<SetDeviceGroup>(set_device_group::Variables {
                device_ids: self.device_ids,
                name,
            })
            .await?;
        invocation.output.data(&answer, |_| {
            let mut table = Table::record();
            table.pair("Grouping", "Saved");
            table
        })
    }
}

/// # Errors
/// Returns the hub refusal if this is not a personal login.
pub async fn read(invocation: &Invocation) -> Result<(), Failure> {
    let answer = invocation
        .hub()?
        .run::<DeviceMap>(device_map::Variables {})
        .await?;
    invocation.output.data(&answer, |data| {
        let mut table = Table::new(vec![
            "Device",
            "Group",
            "Latitude",
            "Longitude",
            "Accuracy (m)",
            "Observed",
        ]);
        for entry in &data.device_map {
            let group = match entry.group_name.as_deref() {
                None => "Automatic",
                Some("") => "Separate",
                Some(n) => n,
            };
            let number =
                |v: Option<f64>| Cell::from(v.map_or_else(|| "-".to_owned(), |x| x.to_string()));
            table.row(vec![
                Cell::new(&entry.device_id),
                Cell::new(group),
                number(entry.latitude),
                number(entry.longitude),
                number(entry.accuracy),
                Cell::from(
                    entry
                        .observed_at
                        .as_ref()
                        .map_or_else(|| "-".to_owned(), ToString::to_string),
                ),
            ]);
        }
        table
    })
}
