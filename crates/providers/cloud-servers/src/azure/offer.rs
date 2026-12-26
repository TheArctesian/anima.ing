//! What Azure sells to the subscription in one region, as far as the programs of Anima run on it.

use serde::Deserialize;

use super::{api::Api, machine::group_of, prices, regions, template::DISK_GB};
use crate::{Image, Location, Offer, Price, ProviderError, ServerType, SshKey};

const MOST_CORES: u32 = 16;
/// The sizes for general use, and those with more cores or more memory.
const KINDS: [&str; 4] = ["Standard_B", "Standard_D", "Standard_E", "Standard_F"];
/// Confidential servers, which need a different order.
const CONFIDENTIAL: [&str; 2] = ["Standard_DC", "Standard_EC"];

/// An image of Ubuntu that starts with UEFI. Debian is not offered: Microsoft does not say that its
/// images read the user data.
pub struct ImageKind {
    name: &'static str,
    pub offer: &'static str,
    pub sku: &'static str,
}

const IMAGES: [ImageKind; 3] = [
    ImageKind {
        name: "Ubuntu 26.04 LTS",
        offer: "ubuntu-26_04-lts",
        sku: "server",
    },
    ImageKind {
        name: "Ubuntu 24.04 LTS",
        offer: "ubuntu-24_04-lts",
        sku: "server",
    },
    ImageKind {
        name: "Ubuntu 22.04 LTS",
        offer: "0001-com-ubuntu-server-jammy",
        sku: "22_04-lts-gen2",
    },
];

#[derive(Deserialize)]
struct Kind {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Size {
    resource_type: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    capabilities: Vec<Capability>,
    #[serde(default)]
    restrictions: Vec<Restriction>,
}

#[derive(Deserialize)]
struct Capability {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Restriction {
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct Key {
    id: String,
    name: String,
}

pub fn image(id: &str) -> Option<&'static ImageKind> {
    IMAGES.iter().find(|image| image.offer == id)
}

pub fn is_offered(size: &str) -> bool {
    KINDS.iter().any(|start| size.starts_with(start))
        && !CONFIDENTIAL.iter().any(|start| size.starts_with(start))
}

impl Size {
    fn capability(&self, name: &str) -> Option<&str> {
        let found = self.capabilities.iter().find(|one| one.name == name)?;
        Some(&found.value)
    }

    /// `None` for one that the subscription cannot make there or that the order does not fit.
    fn server_type(self, region: &str) -> Option<ServerType> {
        let refused = (self.restrictions.iter()).any(|one| one.kind.as_deref() == Some("Location"));
        let has = |name, wanted| {
            self.capability(name)
                .is_none_or(|value| value.contains(wanted))
        };
        let fits = has("CpuArchitectureType", "x64")
            && has("HyperVGenerations", "V2")
            && has("DiskControllerTypes", "SCSI");
        if self.resource_type != "virtualMachines" || refused || !fits || !is_offered(&self.name) {
            return None;
        }
        let cores: u32 = self.capability("vCPUs")?.parse().ok()?;
        // Azure writes a part of a GB for the small sizes. No size has more than some 1000 GB.
        let memory: f64 = self.capability("MemoryGB")?.parse().ok()?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "checked to be in the range"
        )]
        let memory_mb = (0.0..1e6)
            .contains(&memory)
            .then_some((memory * 1024.0) as u32)?;
        (cores <= MOST_CORES).then(|| ServerType {
            id: self.name.clone(),
            name: self.name.trim_start_matches("Standard_").replace('_', " "),
            cores,
            memory_mb,
            disk_gb: DISK_GB,
            prices: vec![Price {
                location: region.to_owned(),
                hourly: None,
                monthly: None,
            }],
        })
    }
}

pub async fn read(api: &Api<'_>, region: &str) -> Result<Offer, ProviderError> {
    let sizes: Vec<Size> = api.sizes(region).await?;
    let mut types: Vec<ServerType> = (sizes.into_iter())
        .filter_map(|size| size.server_type(region))
        .collect();
    types.sort_by(|one, other| {
        let key = |of: &ServerType| (of.cores, of.memory_mb);
        key(one)
            .cmp(&key(other))
            .then_with(|| one.id.cmp(&other.id))
    });
    let hourly = prices::hourly(api.rest.caller, region, &KINDS).await;
    for one in &mut types {
        one.prices[0].hourly = hourly.get(&one.id).copied();
    }
    let keys: Vec<Key> = api.keys().await?;
    Ok(Offer {
        currency: "USD".to_owned(),
        locations: vec![Location {
            id: region.to_owned(),
            name: regions::name(region).to_owned(),
        }],
        types,
        images: images(api, region).await?,
        ssh_keys: (keys.into_iter())
            .filter_map(|key| {
                Some(SshKey {
                    id: format!("{}/{}", group_of(&key.id)?, key.name),
                    name: key.name,
                })
            })
            .collect(),
    })
}

/// The images that the region has now.
async fn images(api: &Api<'_>, region: &str) -> Result<Vec<Image>, ProviderError> {
    let mut images = Vec::new();
    for image in &IMAGES {
        let kinds: Vec<Kind> = (api.image_kinds(region, image.offer).await?).unwrap_or_default();
        if kinds.iter().any(|kind| kind.name == image.sku) {
            images.push(Image {
                id: image.offer.to_owned(),
                name: image.name.to_owned(),
                location: Some(region.to_owned()),
            });
        }
    }
    Ok(images)
}
