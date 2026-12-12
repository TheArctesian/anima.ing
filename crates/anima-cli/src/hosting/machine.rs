//! H70, read-only workloads of one machine through the existing inventory roots.

mod documents;

use serde::Serialize;

use crate::applications::{
    reading,
    rows::{Application, Kind},
};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::output::{Output, Table, text::enum_name};

use documents::{
    HostingMachineIdentity, HostingMachineModels, HostingMachineRoutes, HostingMachineStorage,
    hosting_machine_identity, hosting_machine_models, hosting_machine_routes,
    hosting_machine_storage,
};

type Device = hosting_machine_identity::HostingMachineIdentityDevice;
type Copy = hosting_machine_models::HostingMachineModelsModelCopies;
type Route = hosting_machine_routes::HostingMachineRoutesApplicationRoutes;
type Volume = hosting_machine_storage::HostingMachineStorageContainerStorageVolumes;

const MAX_ROWS: usize = 100;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The exact machine ID or name.
    device: String,
}

impl Args {
    /// Read the existing workload inventories for one machine.
    ///
    /// # Errors
    /// The machine did not resolve or its device record could not be read.
    pub async fn run(self, hub: &Hub, output: &Output) -> Result<(), Failure> {
        output.data(&read(hub, &self.device).await?, table)
    }
}

#[derive(Serialize)]
pub(crate) struct Machine {
    device: Device,
    applications: Observation<Rows<ApplicationRow>>,
    models: Observation<Rows<Copy>>,
    storage: Observation<Storage>,
    routes: Observation<Rows<Route>>,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Observation<T> {
    Observed { value: T },
    Unavailable { code: &'static str },
}

impl<T> From<Result<T, Failure>> for Observation<T> {
    fn from(result: Result<T, Failure>) -> Self {
        match result {
            Ok(value) => Self::Observed { value },
            Err(error) => Self::Unavailable { code: error.code() },
        }
    }
}

#[derive(Serialize)]
struct Rows<T> {
    rows: Vec<T>,
    total: usize,
}

impl<T> Rows<T> {
    fn new(mut rows: Vec<T>) -> Self {
        let total = rows.len();
        rows.truncate(MAX_ROWS);
        Self { rows, total }
    }
}

#[derive(Serialize)]
struct Storage {
    volumes: Rows<Volume>,
    usage: Vec<Usage>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplicationRow {
    selection_id: String,
    managed_application_id: Option<String>,
    name: String,
    kind: Kind,
    state: String,
    container_count: usize,
    running_count: usize,
}

impl From<Application> for ApplicationRow {
    fn from(row: Application) -> Self {
        Self {
            selection_id: row.selection_id,
            managed_application_id: row.managed_application_id,
            name: row.name,
            kind: row.kind,
            state: row.state,
            container_count: row.container_count,
            running_count: row.running_count,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    #[serde(rename = "type")]
    kind: String,
    total_count: i64,
    active_count: i64,
    size: Option<String>,
    reclaimable: Option<String>,
}

impl From<hosting_machine_storage::HostingMachineStorageContainerStorageUsage> for Usage {
    fn from(row: hosting_machine_storage::HostingMachineStorageContainerStorageUsage) -> Self {
        Self {
            kind: row.type_,
            total_count: row.total_count,
            active_count: row.active_count,
            size: reported(row.size),
            reclaimable: reported(row.reclaimable),
        }
    }
}

fn reported(text: String) -> Option<String> {
    let value = text.trim();
    (!value.is_empty() && !value.eq_ignore_ascii_case("N/A")).then_some(text)
}

pub(crate) async fn read(hub: &Hub, target: &str) -> Result<Machine, Failure> {
    let device = selected_device(hub, target).await?;
    let id = device.id.as_str();
    let (applications, models, storage, routes) = tokio::join!(
        reading::for_machine(hub, id, &device.name),
        hub.run::<HostingMachineModels>(hosting_machine_models::Variables {}),
        hub.run::<HostingMachineStorage>(hosting_machine_storage::Variables {
            device_id: id.to_owned()
        }),
        hub.run::<HostingMachineRoutes>(hosting_machine_routes::Variables {}),
    );
    Ok(Machine {
        applications: applications
            .map(|rows| Rows::new(rows.into_iter().map(ApplicationRow::from).collect()))
            .into(),
        models: models
            .map_err(Failure::from)
            .map(|answer| {
                Rows::new(
                    answer
                        .model_copies
                        .into_iter()
                        .filter(|copy| copy.place.id == id)
                        .collect(),
                )
            })
            .into(),
        storage: storage
            .map_err(Failure::from)
            .map(|answer| Storage {
                volumes: Rows::new(answer.container_storage.volumes),
                usage: answer
                    .container_storage
                    .usage
                    .into_iter()
                    .map(Usage::from)
                    .collect(),
            })
            .into(),
        routes: routes
            .map_err(Failure::from)
            .map(|answer| {
                Rows::new(
                    answer
                        .application_routes
                        .into_iter()
                        .filter(|route| route.device_id == id)
                        .collect(),
                )
            })
            .into(),
        device,
    })
}

async fn selected_device(hub: &Hub, target: &str) -> Result<Device, Failure> {
    let id = resolve(hub, target).await?;
    let id = uuid::Uuid::parse_str(&id).map_or(id, |id| id.to_string());
    hub.run::<HostingMachineIdentity>(hosting_machine_identity::Variables { id: id.clone() })
        .await?
        .device
        .filter(|device| device.id == id)
        .ok_or_else(|| Failure::NotFound {
            message: "No machine matches this target.".into(),
            hint: None,
        })
}

fn table(machine: &Machine) -> Table {
    let mut table = Table::new(vec!["INVENTORY", "ID", "DETAIL"]);
    table.pair(
        "Machine",
        format!("{} ({})", machine.device.name, machine.device.id),
    );
    table.pair("Status", enum_name(&machine.device.status));
    add(
        &mut table,
        ("Applications", &machine.applications),
        |rows| rows,
        |row| (&row.selection_id, &row.name),
    );
    add(
        &mut table,
        ("Models", &machine.models),
        |rows| rows,
        |row| (&row.id, &row.address),
    );
    add(
        &mut table,
        ("Volumes", &machine.storage),
        |storage| &storage.volumes,
        |row| (&row.name, &row.size),
    );
    if let Observation::Observed { value } = &machine.storage {
        for usage in &value.usage {
            table.row(vec![
                "Docker usage".into(),
                usage.kind.as_str().into(),
                usage.size.as_deref().unwrap_or("Not reported").into(),
            ]);
        }
    }
    add(
        &mut table,
        ("Routes", &machine.routes),
        |rows| rows,
        |row| (&row.id, &row.name),
    );
    table
}

fn add<T, R>(
    table: &mut Table,
    (section, observed): (&str, &Observation<T>),
    rows: impl FnOnce(&T) -> &Rows<R>,
    display: impl Fn(&R) -> (&str, &str),
) {
    match observed {
        Observation::Observed { value } => {
            let rows = rows(value);
            table.row(vec![
                section.into(),
                "".into(),
                format!("{} observed", rows.total).into(),
            ]);
            for row in &rows.rows {
                let (id, detail) = display(row);
                table.row(vec!["".into(), id.into(), detail.into()]);
            }
            if rows.rows.len() < rows.total {
                table.row(vec![
                    "".into(),
                    "".into(),
                    format!("Showing first {}", rows.rows.len()).into(),
                ]);
            }
        }
        Observation::Unavailable { code } => {
            table.row(vec![
                section.into(),
                "".into(),
                format!("Unavailable ({code})").into(),
            ]);
        }
    }
}
