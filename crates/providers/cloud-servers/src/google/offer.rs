//! What Compute Engine sells in one region, as far as the programs of Anima run on it.

use serde::Deserialize;

use super::{Api, prices};
use crate::{Image, Location, Offer, Price, ProviderError, ServerType};

/// The account that publishes the images of Ubuntu. Debian is not offered: Google does not say that
/// its images read the user data.
pub const PUBLISHER: &str = "ubuntu-os-cloud";
/// The families of images. The newest image of a family is used.
const FAMILIES: [(&str, &str); 3] = [
    ("ubuntu-2604-lts-amd64", "Ubuntu 26.04 LTS"),
    ("ubuntu-2404-lts-amd64", "Ubuntu 24.04 LTS"),
    ("ubuntu-2204-lts", "Ubuntu 22.04 LTS"),
];
pub const DISK_GB: u32 = 30;
const MOST_CORES: u32 = 16;

/// The series for general use on `x86_64`, with the kind of disk that each one takes.
const SERIES: [(&str, &str); 10] = [
    ("e2", "pd-balanced"),
    ("n2", "pd-balanced"),
    ("n2d", "pd-balanced"),
    ("t2d", "pd-balanced"),
    ("c3", "pd-balanced"),
    ("c3d", "pd-balanced"),
    ("n4", "hyperdisk-balanced"),
    ("n4d", "hyperdisk-balanced"),
    ("c4", "hyperdisk-balanced"),
    ("c4d", "hyperdisk-balanced"),
];

#[derive(Deserialize)]
struct Zones {
    #[serde(default)]
    items: Vec<Zone>,
}

#[derive(Deserialize)]
struct Zone {
    name: String,
    status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Types {
    #[serde(default)]
    items: Vec<RawType>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawType {
    name: String,
    guest_cpus: u32,
    memory_mb: u32,
    architecture: Option<String>,
    deprecated: Option<serde_json::Value>,
}

/// The kind of disk for a type, or `None` for a type that is not offered.
pub fn disk_kind(server_type: &str) -> Option<&'static str> {
    let (series, size) = server_type.split_once('-')?;
    let plain = !size.contains("lssd") && !size.contains("metal");
    (SERIES.iter())
        .find(|(name, _)| plain && *name == series)
        .map(|(_, disk)| *disk)
}

pub fn is_offered(family: &str) -> bool {
    FAMILIES.iter().any(|(id, _)| *id == family)
}

pub async fn read(api: &Api<'_>, region: &str) -> Result<Offer, ProviderError> {
    let zones = zones(api, region).await?;
    let mut types: Vec<ServerType> = Vec::new();
    for zone in &zones {
        for raw in types_in(api, zone).await? {
            add(&mut types, raw, zone);
        }
    }
    types.sort_by(|one, other| {
        let key = |of: &ServerType| (of.cores, of.memory_mb);
        key(one)
            .cmp(&key(other))
            .then_with(|| one.id.cmp(&other.id))
    });
    let rates = prices::rates(api, region).await;
    for one in &mut types {
        let hourly = rates.hourly(one);
        for price in &mut one.prices {
            price.hourly = hourly;
        }
    }
    Ok(Offer {
        currency: "USD".to_owned(),
        locations: (zones.into_iter())
            .map(|zone| Location {
                name: zone.clone(),
                id: zone,
            })
            .collect(),
        types,
        images: images(api).await?,
        ssh_keys: Vec::new(),
    })
}

async fn zones(api: &Api<'_>, region: &str) -> Result<Vec<String>, ProviderError> {
    let found: Zones = api
        .get("zones?maxResults=500&fields=items(name,status)")
        .await?;
    let start = format!("{region}-");
    let mut zones: Vec<String> = (found.items.into_iter())
        .filter(|zone| zone.status == "UP" && zone.name.starts_with(&start))
        .map(|zone| zone.name)
        .collect();
    zones.sort();
    Ok(zones)
}

async fn types_in(api: &Api<'_>, zone: &str) -> Result<Vec<RawType>, ProviderError> {
    let path = format!(
        "zones/{zone}/machineTypes?maxResults=500&fields=nextPageToken,items(name,guestCpus,memoryMb,architecture,deprecated)"
    );
    let pages = api
        .pages(&path, |page: &Types| page.next_page_token.as_deref())
        .await?;
    Ok(pages.into_iter().flat_map(|page| page.items).collect())
}

/// Adds the type, or the zone to a type that a zone before has too.
fn add(types: &mut Vec<ServerType>, raw: RawType, zone: &str) {
    let runs = raw.architecture.as_deref() != Some("ARM64") && raw.deprecated.is_none();
    if !runs || raw.guest_cpus > MOST_CORES || disk_kind(&raw.name).is_none() {
        return;
    }
    let price = Price {
        location: zone.to_owned(),
        hourly: None,
        monthly: None,
    };
    if let Some(known) = types.iter_mut().find(|one| one.id == raw.name) {
        known.prices.push(price);
        return;
    }
    types.push(ServerType {
        id: raw.name.clone(),
        name: raw.name,
        cores: raw.guest_cpus,
        memory_mb: raw.memory_mb,
        disk_gb: DISK_GB,
        prices: vec![price],
    });
}

/// The families that Google has now.
async fn images(api: &Api<'_>) -> Result<Vec<Image>, ProviderError> {
    let mut images = Vec::new();
    for (family, name) in FAMILIES {
        match api.has_family(family).await {
            Ok(()) => images.push(Image {
                id: family.to_owned(),
                name: name.to_owned(),
                location: None,
            }),
            Err(ProviderError::NotFound) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(images)
}
