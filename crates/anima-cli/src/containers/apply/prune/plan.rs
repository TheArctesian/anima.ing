//! A selected-class, read-only projection of Docker's reported estimates (H106).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    containers::storage, devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation,
    output::Table,
};

#[derive(
    Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, clap::ValueEnum,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Class {
    Containers,
    Networks,
    Images,
}

impl Class {
    fn category(self) -> Option<&'static str> {
        match self {
            Self::Containers => Some("Containers"),
            Self::Networks => None,
            Self::Images => Some("Images"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Containers => "Stopped containers",
            Self::Networks => "Unused networks",
            Self::Images => "Unused images",
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct PlanArgs {
    /// The device's ID or exact name.
    device: String,
    /// A class to preview. Give --class once for each chosen class.
    #[arg(long = "class", value_enum, required = true)]
    classes: Vec<Class>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preview {
    device_id: String,
    classes: Vec<Estimate>,
    estimate_scope: &'static str,
    eligibility: &'static str,
    exclusions: [&'static str; 4],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Estimate {
    class: Class,
    docker_reclaimable: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Report {
    pub(crate) preview: Preview,
}

pub(crate) async fn read(hub: &Hub, device: &str, classes: &[Class]) -> Result<Report, Failure> {
    if classes.is_empty()
        || classes
            .iter()
            .enumerate()
            .any(|(i, class)| classes[..i].contains(class))
    {
        return Err(Failure::Usage {
            message: "Select containers, networks or images, each at most once.".to_owned(),
            hint: None,
        });
    }
    let device_id = resolve(hub, device).await?;
    let storage = storage::fetch_on(hub, &device_id).await?;
    let classes = classes
        .iter()
        .map(|&class| {
            let docker_reclaimable = class
                .category()
                .and_then(|category| storage.usage.iter().find(|row| row.type_ == category))
                .and_then(|row| storage::reported_size(&row.reclaimable))
                .map(str::to_owned);
            Estimate {
                class,
                docker_reclaimable,
            }
        })
        .collect();
    Ok(Report {
        preview: Preview {
            device_id,
            classes,
            estimate_scope: "DOCKER_ENGINE",
            eligibility: "UNOBSERVED",
            exclusions: [
                "VOLUMES",
                "PROTECTED_RESOURCES",
                "ADOPTED_CONTAINERS_AND_NETWORKS",
                "KEPT_IMAGES",
            ],
        },
    })
}

impl PlanArgs {
    /// Reads the Docker usage observation without starting cleanup.
    ///
    /// # Errors
    /// Invalid or duplicate classes, an unknown device or failure to read Docker usage.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let report = read(&invocation.hub()?, &self.device, &self.classes).await?;
        invocation.output.data(&report, table)
    }
}

fn table(report: &Report) -> Table {
    let preview = &report.preview;
    let mut table = Table::record();
    table.pair("Device ID", preview.device_id.as_str());
    for row in &preview.classes {
        table.pair(
            row.class.label(),
            row.docker_reclaimable.as_deref().unwrap_or("Unknown"),
        );
    }
    table.pair("Estimate scope", "Docker engine");
    table.pair(
        "Eligibility",
        "Determined from the machine’s current cleanup policy",
    );
    table.pair(
        "Kept",
        "Volumes, protected resources, adopted containers and networks, and kept images",
    );
    table
}
