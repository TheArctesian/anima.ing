//! What a project can make. A flavor and an image have a different identifier in each region, so
//! an offer names them by their name, and an order finds the identifier in its region.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::Ovhcloud;
use crate::{
    Image, Location, Offer, Price, ProviderError, ServerType, SshKey, error::clean, rest::part,
};

/// The catalogue writes a price in this part of the currency.
const PARTS: f64 = 100_000_000.0;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Flavor {
    id: String,
    name: String,
    region: String,
    vcpus: u32,
    ram: u32,
    disk: u32,
    os_type: String,
    available: bool,
    plan_codes: Option<PlanCodes>,
}

#[derive(Deserialize)]
struct PlanCodes {
    hourly: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawImage {
    id: String,
    name: String,
    region: String,
    status: String,
    visibility: String,
    flavor_type: Option<String>,
}

#[derive(Deserialize)]
struct Key {
    id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Me {
    ovh_subsidiary: String,
}

#[derive(Deserialize, Default)]
struct Catalogue {
    locale: Locale,
    addons: Vec<Addon>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Locale {
    currency_code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Addon {
    plan_code: String,
    pricings: Vec<Pricing>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pricing {
    price: f64,
    interval_unit: String,
}

impl Ovhcloud<'_> {
    pub(super) async fn sold(&self) -> Result<Offer, ProviderError> {
        let mut flavors: Vec<Flavor> = self.api.get(&self.path("flavor")?).await?;
        flavors.retain(Flavor::is_sold);
        let images: Vec<RawImage> = self.api.get(&self.path("image?osType=linux")?).await?;
        let keys: Vec<Key> = self.api.get(&self.path("sshkey")?).await?;
        let catalogue = self.catalogue().await;
        let regions: BTreeSet<&str> = (flavors.iter())
            .map(|flavor| flavor.region.as_str())
            .collect();
        Ok(Offer {
            locations: regions.iter().map(|region| location(region)).collect(),
            images: stock_images(&images, &regions),
            types: types(&flavors, &catalogue),
            ssh_keys: (keys.into_iter())
                .map(|key| SshKey {
                    id: key.id,
                    name: clean(&key.name),
                })
                .collect(),
            currency: catalogue.locale.currency_code,
        })
    }

    pub(super) async fn flavor_names(&self) -> Result<Vec<(String, String)>, ProviderError> {
        let flavors: Vec<Flavor> = self.api.get(&self.path("flavor")?).await?;
        Ok((flavors.into_iter())
            .map(|flavor| (flavor.id, flavor.name))
            .collect())
    }

    /// The identifier of the flavor `name` in `region`.
    pub(super) async fn flavor_in(
        &self,
        region: &str,
        name: &str,
    ) -> Result<String, ProviderError> {
        let path = self.path(&format!("flavor?region={}", part(region)?))?;
        let flavors: Vec<Flavor> = self.api.get(&path).await?;
        (flavors.into_iter())
            .find(|one| one.region == region && one.name == name && one.is_sold())
            .map(|one| one.id)
            .ok_or_else(|| {
                ProviderError::Refused("That type is not sold in that region now.".to_owned())
            })
    }

    /// The identifier of the image `name` in `region`.
    pub(super) async fn image_in(&self, region: &str, name: &str) -> Result<String, ProviderError> {
        let path = self.path(&format!("image?osType=linux&region={}", part(region)?))?;
        let images: Vec<RawImage> = self.api.get(&path).await?;
        (images.into_iter())
            .find(|one| one.region == region && one.name == name && one.is_stock())
            .map(|one| one.id)
            .ok_or_else(|| ProviderError::Refused("That region does not have that image.".into()))
    }

    /// The public price list, in the currency of the account. An offer without prices is better
    /// than no offer, so a fault gives an empty one.
    async fn catalogue(&self) -> Catalogue {
        let subsidiary = match self.api.get::<Me>("me").await {
            Ok(me) if part(&me.ovh_subsidiary).is_ok() => me.ovh_subsidiary,
            // The prices of another country can be in a different currency.
            Err(error) if error.passes() => return Catalogue::default(),
            // An older key without the right to read the account.
            _ => match self.api.endpoint() {
                "ovh-ca" => "CA".to_owned(),
                "ovh-us" => "US".to_owned(),
                _ => "FR".to_owned(),
            },
        };
        let path = format!("order/catalog/public/cloud?ovhSubsidiary={subsidiary}");
        self.api.open(&path).await.unwrap_or_default()
    }
}

impl Flavor {
    /// A Linux server on shared hardware with no GPU: the families b, c, d, i, r and s with one
    /// digit. The GPU families (`a10`, `b300`, `h100`, `l4`, `t1`) and metal (`bm`) differ.
    fn is_sold(&self) -> bool {
        let family = self.name.split('-').next().unwrap_or_default().as_bytes();
        let plain = matches!(family, [letter, digit] if b"bcdirs".contains(letter) && digit.is_ascii_digit());
        plain && self.available && self.os_type == "linux"
    }

    /// The schema says gibibytes, and the API is known to answer in megabytes. No flavor has 2000
    /// gibibytes or less than 2000 megabytes.
    const fn memory_mb(&self) -> u32 {
        if self.ram < 2000 {
            self.ram * 1024
        } else {
            self.ram
        }
    }
}

impl RawImage {
    /// "Ubuntu 24.04" or "Debian 12", and not "Debian 12 - Docker". An image with a flavor type
    /// is for a GPU or for metal only.
    fn is_stock(&self) -> bool {
        let version = (self.name.strip_prefix("Ubuntu ")).or(self.name.strip_prefix("Debian "));
        let numbered = version.is_some_and(|version| {
            !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        });
        numbered
            && self.status == "active"
            && self.visibility == "public"
            && self.flavor_type.is_none()
    }
}

fn types(flavors: &[Flavor], catalogue: &Catalogue) -> Vec<ServerType> {
    let hourly: BTreeMap<&str, f64> = (catalogue.addons.iter())
        .filter_map(|addon| {
            let price = (addon.pricings.iter()).find(|one| one.interval_unit == "hour")?;
            Some((addon.plan_code.as_str(), price.price / PARTS))
        })
        .collect();
    let mut types: BTreeMap<&str, ServerType> = BTreeMap::new();
    for flavor in flavors {
        let plan = (flavor.plan_codes.as_ref()).and_then(|codes| codes.hourly.as_deref());
        let price = Price {
            location: flavor.region.clone(),
            hourly: plan.and_then(|plan| hourly.get(plan).copied()),
            monthly: None,
        };
        let one = types.entry(&flavor.name).or_insert_with(|| ServerType {
            id: flavor.name.clone(),
            name: flavor.name.clone(),
            cores: flavor.vcpus,
            memory_mb: flavor.memory_mb(),
            disk_gb: flavor.disk,
            prices: Vec::new(),
        });
        one.prices.push(price);
    }
    let mut types: Vec<ServerType> = types.into_values().collect();
    types.sort_by_key(|one| (one.cores, one.memory_mb));
    types
}

/// One entry for an image that each region has, otherwise one for each region that has it.
fn stock_images(images: &[RawImage], regions: &BTreeSet<&str>) -> Vec<Image> {
    let mut places: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for image in images.iter().filter(|image| image.is_stock()) {
        if regions.contains(image.region.as_str()) {
            places.entry(&image.name).or_default().insert(&image.region);
        }
    }
    let image = |name: &str, location: Option<&str>| Image {
        id: name.to_owned(),
        name: name.to_owned(),
        location: location.map(str::to_owned),
    };
    (places.iter())
        .flat_map(|(name, places)| {
            if places == regions {
                vec![image(name, None)]
            } else {
                (places.iter())
                    .map(|place| image(name, Some(place)))
                    .collect()
            }
        })
        .collect()
}

/// `GRA11` or `EU-WEST-PAR`, with the city when its letters are known.
fn location(region: &str) -> Location {
    let city = region.split('-').find_map(|part| {
        Some(match part.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "GRA" => "Gravelines",
            "RBX" => "Roubaix",
            "SBG" => "Strasbourg",
            "PAR" => "Paris",
            "BHS" => "Beauharnois",
            "TOR" => "Toronto",
            "DE" => "Frankfurt",
            "UK" => "London",
            "WAW" => "Warsaw",
            "MIL" => "Milan",
            "SGP" => "Singapore",
            "SYD" => "Sydney",
            "MUM" => "Mumbai",
            "VA" => "Vint Hill",
            "OR" => "Hillsboro",
            _ => return None,
        })
    });
    Location {
        id: region.to_owned(),
        name: city.map_or_else(|| region.to_owned(), |city| format!("{city} ({region})")),
    }
}
