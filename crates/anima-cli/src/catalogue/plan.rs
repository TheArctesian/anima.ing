//! H73: bounded observations for one exact Catalogue recipe and machine.

pub(crate) mod comparison;
mod platform;
mod requirements;
mod text;

use std::collections::BTreeSet;

use chrono::{SecondsFormat, Utc};
use graphql_client::GraphQLQuery;
use serde::Serialize;

use crate::{
    containers::apply,
    failure::Failure,
    hosting::readiness::{Ssh, read_device},
    hub::Hub,
    invocation::Invocation,
    output::text::enum_name,
};
use platform::PlatformFit;
use requirements::{Port, Requirements, inspect};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/plan_recipe.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct CataloguePlanRecipe;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/plan_inventory.graphql"
)]
struct CataloguePlanInventory;

/// Read apart from the recipe, so that a hub from before task H281 refuses only this one.
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/plan_form.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct CataloguePlanForm;

use catalogue_plan_form::CataloguePlanFormCatalogueEntryInstallForm as InstallForm;
use catalogue_plan_recipe::CataloguePlanRecipeCatalogueEntryInstall;

const SCOPE: &str = "Observed recipe, processor and Docker ports only. Host sockets, available storage, binding paths and machine policy are unchecked. Install is a separate request.";

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Exact Catalogue entry ID.
    entry: String,
    /// Exact machine ID or name.
    device: String,
    /// Compare the default recipe with another machine. Repeat up to seven times.
    /// All machines must be distinct UUIDs. Each result is advisory.
    #[arg(long = "also", value_name = "DEVICE_ID")]
    also: Vec<String>,
    #[command(flatten)]
    overrides: super::overrides::SettingsArgs,
}

impl Args {
    pub(crate) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if !self.also.is_empty() {
            let ids = comparison::ids(&self.device, &self.also, self.overrides.requested())?;
            let report = comparison::read(&invocation.hub()?, &self.entry, ids).await?;
            return invocation.output.data(&report, comparison::table);
        }
        if self.overrides.requested() {
            return super::overrides::preview(
                invocation,
                &self.entry,
                &self.device,
                self.overrides,
            )
            .await;
        }
        let report = read(&invocation.hub()?, &self.entry, &self.device).await?;
        invocation.output.data(&report, text::table)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Plan {
    entry_id: String,
    entry_name: String,
    recipe_revision: String,
    recipe_read_at: String,
    image_digests: Vec<String>,
    binding_names: Vec<String>,
    requirements: Option<Requirements>,
    default_install: CataloguePlanRecipeCatalogueEntryInstall,
    machine_id: String,
    machine_name: String,
    monitored_status: String,
    machine_record_read_at: String,
    compose_advertisement: Observation<bool>,
    /// The Compose file that an install on the machine takes now, and why (task H281).
    install_form: Observation<InstallForm>,
    /// Whether the images of that file have a build for the processor of the machine (task H315).
    platform_fit: Observation<PlatformFit>,
    published_port_overlap: Observation<PortOverlap>,
    scope: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "state",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum Observation<T> {
    Observed {
        read_at: String,
        value: T,
    },
    Unknown {
        read_at: Option<String>,
        code: &'static str,
    },
    Refused {
        read_at: String,
        code: &'static str,
    },
}

impl<T> Observation<T> {
    fn observed(value: T) -> Self {
        Self::Observed {
            read_at: now(),
            value,
        }
    }

    fn failed(code: &'static str) -> Self {
        Self::failed_at(code, now())
    }

    fn failed_at(code: &'static str, at: String) -> Self {
        if matches!(code, "FORBIDDEN" | "UNAUTHENTICATED") {
            Self::Refused { read_at: at, code }
        } else {
            Self::Unknown {
                read_at: Some(at),
                code,
            }
        }
    }

    const fn unknown(code: &'static str) -> Self {
        Self::Unknown {
            read_at: None,
            code,
        }
    }
}

#[derive(Debug, Serialize)]
struct PortOverlap {
    // Supported published address forms are treated conservatively by number and protocol.
    overlaps: BTreeSet<Overlap>,
    complete: bool,
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
struct Overlap {
    #[serde(flatten)]
    port: Port,
    container: String,
}

/// H224: whether `anima hosting setup` gives H69 guidance of this machine for an observation. An
/// SSH block and an `UNAVAILABLE` or `CONFLICT` Docker read (H176, Section 4.4) have a step. A
/// missing Compose advertisement has guidance (a step, the H227 limit or both), also for an offline
/// machine. A refused credential, the recipe, the Docker row of an offline machine and the ports in
/// use have none. `anima hosting setup` itself names the connection check for each failed Docker
/// read, a wider rule than this one of H176.
fn setup_has_a_step(ports: &Observation<PortOverlap>, advertised: &Observation<bool>) -> bool {
    matches!(
        ports,
        Observation::Unknown {
            code: "SSH_DISABLED"
                | "SSH_CREDENTIAL_MISSING"
                | "SSH_HOST_KEY_NOT_ACCEPTED"
                | "UNAVAILABLE"
                | "CONFLICT",
            ..
        }
    ) || matches!(advertised, Observation::Observed { value: false, .. })
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

async fn recipe(
    hub: &Hub,
    entry: &str,
) -> Result<catalogue_plan_recipe::CataloguePlanRecipeCatalogueEntry, Failure> {
    hub.run::<CataloguePlanRecipe>(catalogue_plan_recipe::Variables {
        id: entry.to_owned(),
    })
    .await?
    .catalogue_entry
    .filter(|item| item.id == entry)
    .ok_or_else(|| Failure::NotFound {
        message: "That Catalogue entry is unavailable.".into(),
        hint: None,
    })
}

pub(crate) async fn read(hub: &Hub, entry: &str, device: &str) -> Result<Plan, Failure> {
    let recipe = recipe(hub, entry).await?;
    let recipe_read_at = now();
    let requirements = Requirements::read(&recipe.compose_file);
    let (device, ssh) = read_device(hub, device).await?;
    let machine_record_read_at = now();
    let (ports, advertisement, form, platform_fit) = tokio::join!(
        docker(hub, &device.id, &ssh, requirements.as_ref()),
        advertised(hub, &device.id),
        install_form(hub, &recipe.id, &device.id),
        platform::read(hub, &recipe.id, &device.id),
    );
    Ok(Plan {
        entry_id: recipe.id,
        entry_name: recipe.name,
        recipe_revision: recipe.hosting_revision,
        recipe_read_at,
        image_digests: recipe.digests,
        binding_names: recipe.environment_variables,
        requirements,
        default_install: recipe.install,
        machine_id: device.id,
        machine_name: device.name,
        monitored_status: enum_name(&device.status),
        machine_record_read_at,
        compose_advertisement: advertisement,
        install_form: form,
        platform_fit,
        published_port_overlap: ports,
        scope: SCOPE,
    })
}

async fn install_form(hub: &Hub, entry: &str, device: &str) -> Observation<InstallForm> {
    let variables = catalogue_plan_form::Variables {
        id: entry.to_owned(),
        device_id: device.to_owned(),
    };
    match hub.run::<CataloguePlanForm>(variables).await {
        Ok(data) => data.catalogue_entry.map_or_else(
            || Observation::failed("NOT_FOUND"),
            |found| Observation::observed(found.install_form),
        ),
        Err(error) => Observation::failed(error.code().as_str()),
    }
}

async fn advertised(hub: &Hub, id: &str) -> Observation<bool> {
    match apply::list_targets(hub).await {
        Ok(targets) => Observation::observed(targets.iter().any(|target| target.id == id)),
        Err(error) => Observation::failed(error.code()),
    }
}

async fn docker(
    hub: &Hub,
    id: &str,
    ssh: &Ssh,
    requirements: Option<&Requirements>,
) -> Observation<PortOverlap> {
    let Some(requirements) = requirements else {
        return Observation::unknown("RECIPE_SHAPE");
    };
    if let Some(code) = ssh.block_code() {
        return Observation::unknown(code);
    }
    let variables = catalogue_plan_inventory::Variables {
        device_id: id.to_owned(),
    };
    let rows = match hub.run::<CataloguePlanInventory>(variables).await {
        Ok(data) => data.containers,
        Err(error) => return Observation::failed(error.code().as_str()),
    };
    let mut overlaps = BTreeSet::new();
    let mut complete = true;
    for item in rows {
        for binding in &item.ports {
            for &port in &requirements.published_ports {
                match inspect(binding, port) {
                    Some(true) => {
                        overlaps.insert(Overlap {
                            port,
                            container: item.name.clone(),
                        });
                    }
                    Some(false) => {}
                    None => complete = false,
                }
            }
        }
    }
    Observation::observed(PortOverlap { overlaps, complete })
}
