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
            "Approximate",
            "Group",
            "Pin",
            "Pin latitude",
            "Pin longitude",
            "Category",
            "Source",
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
                Cell::new(if entry.automatic_location {
                    "On"
                } else {
                    "Off"
                }),
                Cell::new(group),
                Cell::new(entry.pin_name.as_deref().unwrap_or("-")),
                number(entry.pin_latitude),
                number(entry.pin_longitude),
                Cell::new(entry.category.as_deref().unwrap_or("Automatic")),
                Cell::new(entry.source.as_deref().unwrap_or("-")),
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

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/map.graphql",
    response_derives = "Serialize"
)]
pub struct SetDevicePlacement;

/// Replace shared settings. Omitted settings return to automatic.
#[derive(Debug, clap::Args)]
pub struct Placement {
    device_id: String,
    /// Change only automatic approximate reporting on the hub.
    #[arg(long, value_name="true|false", conflicts_with_all=["name","latitude","longitude","category"])]
    automatic_location: Option<bool>,
    #[arg(long, requires_all=["latitude","longitude"])]
    name: Option<String>,
    #[arg(long, requires = "name", allow_negative_numbers = true)]
    latitude: Option<f64>,
    #[arg(long, requires = "name", allow_negative_numbers = true)]
    longitude: Option<f64>,
    #[arg(long, value_parser=["cloud","server","mobile","workstation"])]
    category: Option<String>,
}

impl Placement {
    /// # Errors
    /// Returns the hub refusal when the setting cannot be changed.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = invocation
            .hub()?
            .run::<SetDevicePlacement>(set_device_placement::Variables {
                device_id: self.device_id,
                input: Some(set_device_placement::DevicePlacementInput {
                    automatic_location: self.automatic_location,
                    pin_name: self.name,
                    pin_latitude: self.latitude,
                    pin_longitude: self.longitude,
                    category: self.category,
                }),
            })
            .await?;
        invocation.output.data(&answer, |_| {
            let mut table = Table::record();
            table.pair("Placement", "Saved");
            table
        })
    }
}
