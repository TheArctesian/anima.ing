//! The ordinary Docker inventory projection for one exact device and container.

use graphql_client::GraphQLQuery;
use serde::Serialize;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    output::{Table, text::enum_name},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/summary.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct ContainerInventorySummary;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Summary {
    device_id: String,
    #[serde(flatten)]
    observed: container_inventory_summary::ContainerInventorySummaryContainers,
}

pub(crate) async fn read(
    hub: &Hub,
    device: &str,
    container: &str,
) -> Result<Option<Summary>, Failure> {
    let device_id = Uuid::parse_str(device)
        .map_err(|_| Failure::Usage {
            message: "Pass the exact device ID for an inventory summary.".into(),
            hint: None,
        })?
        .to_string();
    if container.len() != 64 || !container.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Failure::Usage {
            message: "Pass the full 64-digit container ID for an inventory summary.".into(),
            hint: None,
        });
    }
    let variables = container_inventory_summary::Variables {
        device_id: device_id.clone(),
    };
    let found = hub.run::<ContainerInventorySummary>(variables).await?;
    Ok(found
        .containers
        .into_iter()
        .find(|row| row.container_id.eq_ignore_ascii_case(container))
        .map(|observed| Summary {
            device_id,
            observed,
        }))
}

pub(super) fn table(summary: Option<&Summary>) -> Table {
    let mut table = Table::record();
    let Some(summary) = summary else {
        table.pair("Inventory", "No matching container on this device.");
        return table;
    };
    let row = &summary.observed;
    table.pair("Device", summary.device_id.as_str());
    table.pair("Container", row.container_id.as_str());
    table.pair("Name", row.name.as_str());
    table.pair("Image", row.image.as_str());
    table.pair("Observed state", enum_name(&row.observed_state));
    table.pair("Observed health", enum_name(&row.observed_health));
    table.pair("Created", row.created_at.as_deref().unwrap_or("Unknown"));
    table.pair(
        "Managed application",
        row.managed_application_id
            .as_deref()
            .unwrap_or("Unassigned"),
    );
    for port in &row.ports {
        table.pair("Observed port", port.as_str());
    }
    table
}
