//! Read the model address catalogue. The ordinary Hub schema provides no authenticated local listener status.

use serde::Serialize;
use uuid::Uuid;

use super::documents::{ModelEndpoint, model_endpoint};
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

#[derive(Debug, clap::Args)]
pub struct EndpointArgs {
    /// The enrolled machine's exact device ID.
    device: Uuid,
    /// The canonical model, exact alias, or canonical name:tag.
    model: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EndpointEvidence {
    pub device: model_endpoint::ModelEndpointDevice,
    pub requested: String,
    pub model: String,
    pub aliases: Vec<String>,
    pub variants: Vec<VariantEvidence>,
    pub local_address: LocalAddress,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VariantEvidence {
    pub address: String,
    pub catalogue_loads: Vec<Option<String>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LocalAddress {
    HostOnlyUnverified,
    UnsupportedPlatform,
    UnknownPlatform,
}

impl LocalAddress {
    fn words(&self) -> &'static str {
        match self {
            Self::HostOnlyUnverified => "Unavailable off-host · listener unverified",
            Self::UnsupportedPlatform => "Not supported on the selected platform",
            Self::UnknownPlatform => "Selected platform unknown · listener unverified",
        }
    }
}

fn absent(message: &str) -> Failure {
    Failure::NotFound {
        message: message.to_owned(),
        hint: None,
    }
}

pub(crate) async fn observe(
    hub: &Hub,
    (device, target): (Uuid, &str),
) -> Result<EndpointEvidence, Failure> {
    let device_id = device.to_string();
    let results = hub
        .run::<ModelEndpoint>(model_endpoint::Variables {
            device: device_id.clone(),
            target: target.to_owned(),
        })
        .await?;
    let device = results
        .device
        .filter(|selected| selected.id == device_id)
        .ok_or_else(|| absent("No such machine."))?;
    let model = results
        .library_model
        .ok_or_else(|| absent("No matching model."))?;
    let exact = target == model.name || model.aliases.iter().any(|alias| alias == target);
    let catalogue = results
        .model_address_models
        .into_iter()
        .find(|entry| entry.id == model.name && entry.anima.alias.is_none());
    let variants: Vec<_> = model
        .variants
        .into_iter()
        .filter(|variant| exact || variant.address == target)
        .map(|variant| VariantEvidence {
            address: variant.address,
            catalogue_loads: catalogue
                .as_ref()
                .and_then(|offer| {
                    offer
                        .anima
                        .variants
                        .iter()
                        .find(|row| row.tag == variant.tag)
                })
                .into_iter()
                .flat_map(|row| &row.copies)
                .filter(|copy| copy.node.id == device.id)
                .map(|copy| copy.load.clone())
                .collect(),
        })
        .collect();
    if !exact && variants.is_empty() {
        return Err(absent("No matching canonical variant address."));
    }
    use model_endpoint::OperatingSystem::{IPADOS, LINUX, MACOS, WINDOWS};
    let local_address = match device.os {
        MACOS | LINUX => LocalAddress::HostOnlyUnverified,
        WINDOWS | IPADOS => LocalAddress::UnsupportedPlatform,
        _ => LocalAddress::UnknownPlatform,
    };
    Ok(EndpointEvidence {
        device,
        requested: target.to_owned(),
        model: model.name,
        aliases: model.aliases,
        variants,
        local_address,
    })
}

impl EndpointArgs {
    /// Prints exact host, alias, and catalogue observations.
    ///
    /// # Errors
    /// The Hub refusal, an unknown target, or output failure.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let evidence = observe(&invocation.hub()?, (self.device, &self.model)).await?;
        invocation.output.data(&evidence, record)
    }
}

fn record(evidence: &EndpointEvidence) -> Table {
    let mut table = Table::record();
    table.pair(
        "Machine",
        format!("{} ({})", evidence.device.name, evidence.device.id),
    );
    table.pair("Model", evidence.model.as_str());
    table.pair("Aliases", evidence.aliases.join(", "));
    table.pair("Local address", evidence.local_address.words());
    for variant in &evidence.variants {
        let seen = if variant.catalogue_loads.is_empty() {
            "No eligible catalogue entry".to_owned()
        } else {
            let loads = variant
                .catalogue_loads
                .iter()
                .map(|load| load.as_deref().unwrap_or("load unknown"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("Catalogue load · {loads}")
        };
        table.pair(&variant.address, seen);
    }
    table
}
