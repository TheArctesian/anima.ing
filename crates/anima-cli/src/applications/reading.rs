use futures_util::{StreamExt as _, stream};
use serde::Serialize;

use super::documents::{
    ApplicationInventory, ApplicationMachines, application_inventory, application_machines,
};
use super::rows::{Application, Kind, applications};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::output::text::clean;
use crate::paging;

const PARALLEL_MACHINES: usize = 8;
const MAX_MACHINES: usize = 200;

crate::connection_page!(application_machines::ApplicationMachinesDevices);

#[derive(Default)]
pub(crate) struct Filter {
    pub device: Option<String>,
    pub search: Option<String>,
    pub kind: Option<Kind>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Inventory {
    pub applications: Vec<Application>,
    pub errors: Vec<MachineError>,
    pub complete: bool,
    pub count: usize,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MachineError {
    pub device_id: String,
    pub machine: Option<String>,
    pub code: String,
    pub reason: String,
}

struct Machine {
    id: String,
    name: Option<String>,
}

pub(crate) async fn list(
    hub: &Hub,
    filter: Filter,
    limit: usize,
    after: Option<&str>,
) -> Result<Inventory, Failure> {
    let start = offset(after)?;
    let machines = targets(hub, filter.device.as_deref()).await?;
    let mut reads = stream::iter(machines.into_iter().map(|machine| async move {
        let result = read(hub, &machine).await;
        (machine, result)
    }))
    .buffered(PARALLEL_MACHINES);
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    let term = filter.search.as_deref().unwrap_or("").trim().to_lowercase();
    while let Some((machine, result)) = reads.next().await {
        match result {
            Ok(group) => rows.extend(
                group
                    .into_iter()
                    .filter(|row| row.matches(filter.kind, &term)),
            ),
            Err(error) => errors.push(MachineError {
                device_id: machine.id,
                machine: machine.name,
                code: error.code().to_owned(),
                reason: clean(&error.to_string()).chars().take(500).collect(),
            }),
        }
    }
    let count = rows.len();
    let applications: Vec<_> = rows.into_iter().skip(start).take(limit).collect();
    let next = start.saturating_add(applications.len());
    Ok(Inventory {
        applications,
        complete: errors.is_empty(),
        errors,
        count,
        next_cursor: (next < count).then(|| next.to_string()),
    })
}

fn offset(after: Option<&str>) -> Result<usize, Failure> {
    after.map_or(Ok(0), |value| {
        value.parse::<usize>().map_err(|_| Failure::Usage {
            message: "Use the nextCursor from an application list as --after.".to_owned(),
            hint: None,
        })
    })
}

pub(crate) async fn show(hub: &Hub, target: &str, selection: &str) -> Result<Application, Failure> {
    let machine = exact_target(hub, target).await?;
    read(hub, &machine)
        .await?
        .into_iter()
        .find(|item| item.selection_id == selection)
        .ok_or_else(|| Failure::NotFound {
            message: format!(
                "That application selection is not on device {}.",
                machine.id
            ),
            hint: None,
        })
}

async fn read(hub: &Hub, machine: &Machine) -> Result<Vec<Application>, Failure> {
    let variables = application_inventory::Variables {
        device_id: machine.id.clone(),
    };
    let rows = hub.run::<ApplicationInventory>(variables).await?.containers;
    Ok(applications(rows, &machine.id, machine.name.as_deref()))
}

async fn exact_target(hub: &Hub, target: &str) -> Result<Machine, Failure> {
    let resolved = resolve(hub, target).await?;
    let id = uuid::Uuid::parse_str(&resolved).map_or(resolved, |id| id.to_string());
    Ok(Machine {
        id,
        name: uuid::Uuid::parse_str(target)
            .is_err()
            .then(|| target.to_owned()),
    })
}

async fn targets(hub: &Hub, target: Option<&str>) -> Result<Vec<Machine>, Failure> {
    if let Some(device) = target {
        return Ok(vec![exact_target(hub, device).await?]);
    }
    let devices = paging::fetch(None, true, |after| async move {
        Ok(hub
            .run::<ApplicationMachines>(application_machines::Variables {
                first: Some(paging::MAX_PAGE),
                after,
            })
            .await?
            .devices)
    })
    .await?;
    let found: Vec<_> = devices
        .edges
        .into_iter()
        .map(|edge| edge.node)
        .filter(|node| node.ssh.enabled)
        .map(|node| Machine {
            id: node.id,
            name: Some(node.name),
        })
        .collect();
    if found.len() > MAX_MACHINES {
        return Err(Failure::Usage {
            message: format!(
                "More than {MAX_MACHINES} machines have SSH enabled. Give one device ID or name."
            ),
            hint: None,
        });
    }
    Ok(found)
}
