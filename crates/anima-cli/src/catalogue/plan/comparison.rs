//! H134 compares observed Docker port fit using one recipe and one target list.
use super::{
    CataloguePlanRecipeCatalogueEntryInstall, Observation, PlatformFit, PortOverlap, Requirements,
    SCOPE, apply, docker, enum_name, now, platform, read_device, recipe, text,
};
use crate::{failure::Failure, hub::Hub, output::Table};
use serde::Serialize;
use std::collections::BTreeSet;
use uuid::Uuid;

pub(crate) fn ids(first: &str, also: &[String], overrides: bool) -> Result<Vec<Uuid>, Failure> {
    let invalid = || Failure::Usage {
        message: "Compare two to eight distinct machine UUIDs without overrides or a revision."
            .into(),
        hint: None,
    };
    if overrides || !(1..=7).contains(&also.len()) {
        return Err(invalid());
    }
    let mut seen = BTreeSet::new();
    std::iter::once(first)
        .chain(also.iter().map(String::as_str))
        .map(|s| {
            Uuid::parse_str(s)
                .ok()
                .filter(|id| !id.is_nil() && seen.insert(*id))
                .ok_or_else(invalid)
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Comparison {
    entry_id: String,
    image_digests: Vec<String>,
    recipe_revision: String,
    recipe_read_at: String,
    default_install: CataloguePlanRecipeCatalogueEntryInstall,
    requirements: Option<Requirements>,
    machines: Vec<Target>,
    scope: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    machine_id: String,
    record: Observation<Record>,
    compose_advertisement: Observation<bool>,
    published_port_overlap: Observation<PortOverlap>,
    port_fit: &'static str,
    /// Task H315: whether the images of the file that the install takes have a build for the
    /// processor of the machine.
    platform_fit: Observation<PlatformFit>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    name: String,
    monitored_status: String,
    metrics_stale: bool,
}

pub(crate) async fn read(hub: &Hub, entry: &str, ids: Vec<Uuid>) -> Result<Comparison, Failure> {
    let entry = recipe(hub, entry).await?;
    let recipe_read_at = now();
    let requirements = Requirements::read(&entry.compose_file);
    let targets = apply::list_targets(hub).await;
    let at = now();
    let mut machines = Vec::new();
    for id in ids {
        let machine_id = id.to_string();
        let advertisement = match &targets {
            Ok(rows) => Observation::Observed {
                read_at: at.clone(),
                value: rows.iter().any(|r| r.id == machine_id),
            },
            Err(error) => Observation::failed_at(error.code(), at.clone()),
        };
        let wanted = (entry.id.as_str(), requirements.as_ref());
        machines.push(observe(hub, machine_id, wanted, advertisement).await);
    }
    Ok(Comparison {
        entry_id: entry.id,
        image_digests: entry.digests,
        recipe_revision: entry.hosting_revision,
        recipe_read_at,
        default_install: entry.install,
        requirements,
        machines,
        scope: SCOPE,
    })
}

/// The third argument is the entry identifier and the requirements of its Compose file.
async fn observe(
    hub: &Hub,
    machine_id: String,
    (entry_id, requirements): (&str, Option<&Requirements>),
    compose_advertisement: Observation<bool>,
) -> Target {
    let (record, ports) = match read_device(hub, &machine_id).await {
        Ok((device, ssh)) => {
            let status = enum_name(&device.status);
            let offline = status == "DOWN";
            let record = Observation::observed(Record {
                name: device.name,
                monitored_status: status,
                metrics_stale: device.metrics_stale,
            });
            let ports = if offline {
                Observation::unknown("OFFLINE")
            } else {
                docker(hub, &machine_id, &ssh, requirements).await
            };
            (record, ports)
        }
        Err(error) => (
            Observation::failed(error.code()),
            Observation::unknown("DEVICE_UNAVAILABLE"),
        ),
    };
    let port_fit = match &ports {
        Observation::Unknown {
            code: "OFFLINE", ..
        } => "Offline",
        Observation::Observed { value, .. } if !value.overlaps.is_empty() => "Port in use",
        Observation::Observed { value, .. } if value.complete => "Can run",
        _ => "Not read",
    };
    let platform_fit = platform::read(hub, entry_id, &machine_id).await;
    Target {
        machine_id,
        record,
        compose_advertisement,
        published_port_overlap: ports,
        port_fit,
        platform_fit,
    }
}

pub(super) fn table(report: &Comparison) -> Table {
    let mut table = Table::record();
    table.pair(
        "Recipe",
        format!("{} · {}", report.entry_id, report.recipe_revision),
    );
    table.pair("Read", report.recipe_read_at.as_str());
    table.pair("Scope", report.scope);
    if report.default_install.refusal.is_some() {
        table.pair(
            "Default install",
            report
                .default_install
                .reason
                .as_deref()
                .unwrap_or("Refused"),
        );
    }
    if report.default_install.needs_open_to_network {
        table.pair("Network access", "Required · machine setting unchecked");
    }
    for row in &report.machines {
        machine_rows(&mut table, row);
    }
    table
}

/// The rows of one compared machine. H224: the setup pointer needs a machine record that was read.
fn machine_rows(table: &mut Table, row: &Target) {
    table.pair("Machine", row.machine_id.as_str());
    table.pair(
        "Monitor",
        row.record.show(|r| {
            format!(
                "{} · {}{}",
                r.name,
                r.monitored_status,
                if r.metrics_stale {
                    " · stale metrics"
                } else {
                    ""
                }
            )
        }),
    );
    table.pair("Port fit", row.port_fit);
    table.pair("Processor", row.platform_fit.show(platform::summary));
    table.pair(
        "Docker",
        row.published_port_overlap.show(text::port_summary),
    );
    table.pair(
        "Compose",
        row.compose_advertisement.show(|v| {
            if *v {
                "Advertised".into()
            } else {
                "No recent advertisement".into()
            }
        }),
    );
    if matches!(row.record, Observation::Observed { .. }) {
        text::setup_pointer(
            table,
            &row.machine_id,
            &row.published_port_overlap,
            &row.compose_advertisement,
        );
    }
}
