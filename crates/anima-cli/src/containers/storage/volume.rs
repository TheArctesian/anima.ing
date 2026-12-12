//! The normalized inventory for one exact Docker volume (H105).

use std::collections::BTreeSet;

use graphql_client::GraphQLQuery;
use serde::Serialize;

use crate::{
    devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation, output::Table,
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/storage/volume.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct ContainerVolumeRead;

type Observed = container_volume_read::ContainerVolumeReadContainerStorageVolumes;

#[derive(Debug, clap::Args)]
pub struct VolumeArgs {
    /// The device's ID or exact name.
    device: String,
    /// The volume's exact Docker name.
    volume: String,
}

#[derive(Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum UseState {
    Attached,
    ReportedUnused,
    Unknown,
}

#[derive(Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum ConsumerEvidence {
    MatchesCount,
    Partial,
    CountUnavailable,
    Discrepancy,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Volume {
    device_id: String,
    use_state: UseState,
    consumer_evidence: ConsumerEvidence,
    #[serde(flatten)]
    observed: Observed,
}

impl Volume {
    fn new(device_id: String, observed: Observed) -> Self {
        let count = observed
            .container_count
            .and_then(|count| usize::try_from(count).ok());
        let named = observed.containers.iter().collect::<BTreeSet<_>>().len();
        let identified = observed.observed_consumers.len();
        let known = named.max(identified);
        let consumer_evidence = match count {
            None => ConsumerEvidence::CountUnavailable,
            Some(count) if count < known => ConsumerEvidence::Discrepancy,
            Some(count) if identified < count => ConsumerEvidence::Partial,
            Some(_) => ConsumerEvidence::MatchesCount,
        };
        let use_state = match (count, known) {
            (Some(0), 0) => UseState::ReportedUnused,
            (Some(0), _) | (None, 0) => UseState::Unknown,
            _ => UseState::Attached,
        };
        Self {
            device_id,
            use_state,
            consumer_evidence,
            observed,
        }
    }
}

pub(crate) async fn read(hub: &Hub, device: &str, volume: &str) -> Result<Option<Volume>, Failure> {
    let device_id = resolve(hub, device).await?;
    let variables = container_volume_read::Variables {
        device_id: device_id.clone(),
    };
    let response = hub.run::<ContainerVolumeRead>(variables).await?;
    Ok(response
        .container_storage
        .volumes
        .into_iter()
        .find(|row| row.name == volume)
        .map(|row| Volume::new(device_id, row)))
}

#[derive(Serialize)]
pub(crate) struct ResultRow {
    pub(crate) volume: Option<Volume>,
}

impl VolumeArgs {
    /// Reads ordinary data for one exact volume.
    ///
    /// # Errors
    /// The hub's refusal, or a failure finding the device or writing the result.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let volume = read(&invocation.hub()?, &self.device, &self.volume).await?;
        invocation.output.data(&ResultRow { volume }, table)
    }
}

fn table(read: &ResultRow) -> Table {
    let mut table = Table::record();
    let Some(volume) = &read.volume else {
        table.pair(
            "Volume",
            "The device reported no volume with this exact name.",
        );
        return table;
    };
    table.pair("Device", volume.device_id.as_str());
    table.pair("Volume", volume.observed.name.as_str());
    table.pair("Driver", volume.observed.driver.as_str());
    table.pair("Reported size", volume.observed.size.as_str());
    table.pair(
        "Use",
        match volume.use_state {
            UseState::Attached => "Attached",
            UseState::ReportedUnused => "Reported unused",
            UseState::Unknown => "Unknown",
        },
    );
    table.pair(
        "Reported references",
        volume
            .observed
            .container_count
            .map_or_else(|| "Unknown".to_owned(), |count| count.to_string()),
    );
    table.pair(
        "Consumer evidence",
        match volume.consumer_evidence {
            ConsumerEvidence::MatchesCount => "Matches reported count",
            ConsumerEvidence::Partial => "Some consumer IDs are unavailable",
            ConsumerEvidence::CountUnavailable => "Reference count unavailable",
            ConsumerEvidence::Discrepancy => "Observed consumers exceed the reported count",
        },
    );
    for name in &volume.observed.containers {
        table.pair("Reported consumer name", name.as_str());
    }
    for consumer in &volume.observed.observed_consumers {
        table.pair(consumer.name.as_str(), consumer.container_id.as_str());
    }
    table
}
