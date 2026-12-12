//! Current resource observations from the authorized container inventory (HOST-018).

use crate::{
    devices::get::resolve,
    failure::Failure,
    hub::Hub,
    output::{Cell, Table},
};

use super::super::documents::{ContainerUsageList, container_usage_list};

type Row = container_usage_list::ContainerUsageListContainers;

/// Read the exact device's current observations for its listed containers.
pub(crate) async fn fetch(hub: &Hub, device: &str) -> Result<Vec<Row>, Failure> {
    let device_id = resolve(hub, device).await?;
    let variables = container_usage_list::Variables { device_id };
    Ok(hub.run::<ContainerUsageList>(variables).await?.containers)
}

pub(super) fn table(found: &Vec<Row>) -> Table {
    let mut table = Table::new(vec![
        "ID",
        "NAME",
        "CPU",
        "MEMORY (B)",
        "LIMIT (B)",
        "OBSERVED AT",
    ]);
    for row in found {
        let usage = row.usage.as_ref();
        let cpu = usage
            .and_then(|observed| observed.cpu_percent)
            .map_or_else(|| "Unavailable".to_owned(), |value| format!("{value}%"));
        let memory = bytes(usage.map(|observed| observed.memory_bytes));
        let limit = bytes(usage.and_then(|observed| observed.memory_limit_bytes));
        let at = usage.map_or("Unavailable", |observed| observed.at.as_str());
        table.row(vec![
            row.id.as_str().into(),
            row.name.as_str().into(),
            Cell::new(&cpu),
            Cell::new(&memory),
            Cell::new(&limit),
            at.into(),
        ]);
    }
    table
}

fn bytes(value: Option<f64>) -> String {
    value.map_or_else(|| "Unavailable".to_owned(), |bytes| bytes.to_string())
}
