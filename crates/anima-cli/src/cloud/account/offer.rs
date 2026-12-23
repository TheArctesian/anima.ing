//! What an account can make in one place. A provider can have some hundred types in some dozen
//! places, so the places come first and the types only for one of them.

use serde::Serialize;

use crate::cloud::documents::{CloudAccountOptions, cloud_account_options};
use crate::failure::{Failure, Hint};
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::Table;
use cloud_account_options::{
    CloudAccountOptionsCloudAccountOptions as Options,
    CloudAccountOptionsCloudAccountOptionsLocations as Location,
    CloudAccountOptionsCloudAccountOptionsSshKeys as SshKey,
};

#[derive(Debug, clap::Args)]
pub struct OptionsArgs {
    /// The ID or exact label of the account; leave it out when there is only one.
    account: Option<String>,
    /// The ID of a place: shows its types, prices and images.
    #[arg(long)]
    location: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub currency: String,
    pub locations: Vec<Location>,
    pub types: Vec<Size>,
    pub images: Vec<Image>,
    pub ssh_keys: Vec<SshKey>,
}

/// A type that the place can make now.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub id: String,
    pub name: String,
    pub cores: i64,
    pub memory_mb: i64,
    pub disk_gb: i64,
    pub hourly: Option<f64>,
    pub monthly: Option<f64>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Image {
    pub id: String,
    pub name: String,
}

impl Offer {
    /// # Errors
    /// The refusal of the hub, or of the provider through it.
    pub async fn read(hub: &Hub, account: &str, location: Option<&str>) -> Result<Self, HubError> {
        let account = account.to_owned();
        let answer = hub
            .run::<CloudAccountOptions>(cloud_account_options::Variables { account })
            .await?;
        Ok(Self::of(answer.cloud_account_options, location))
    }

    fn of(all: Options, location: Option<&str>) -> Self {
        let mut offer = Self {
            currency: all.currency,
            locations: all.locations,
            types: Vec::new(),
            images: Vec::new(),
            ssh_keys: all.ssh_keys,
        };
        let Some(place) = location else {
            return offer;
        };
        for one in all.types {
            let Some(price) = one.prices.iter().find(|price| price.location == place) else {
                continue;
            };
            offer.types.push(Size {
                hourly: price.hourly,
                monthly: price.monthly,
                id: one.id,
                name: one.name,
                cores: one.cores,
                memory_mb: one.memory_mb,
                disk_gb: one.disk_gb,
            });
        }
        let here = |only: &Option<String>| only.as_deref().is_none_or(|only| only == place);
        offer.images = (all.images.into_iter().filter(|one| here(&one.location)))
            .map(|one| Image {
                id: one.id,
                name: one.name,
            })
            .collect();
        offer
    }

    /// The price of a type as a person reads it.
    #[must_use]
    pub fn price(&self, size: &Size) -> String {
        let amount = |value: Option<f64>, digits: usize, per: &str| {
            value.map(|value| format!("{value:.digits$} {} {per}", self.currency))
        };
        let parts: Vec<String> = [
            amount(size.hourly, 4, "an hour"),
            amount(size.monthly, 2, "a month"),
        ]
        .into_iter()
        .flatten()
        .collect();
        if parts.is_empty() {
            "the provider does not say the price here".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

impl OptionsArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = super::find(&hub, self.account.as_deref()).await?;
        let offer = Offer::read(&hub, &account.id, self.location.as_deref()).await?;
        if let Some(place) = &self.location
            && !offer.locations.iter().any(|one| one.id == *place)
        {
            return Err(Failure::NotFound {
                message: format!("The account has no place {place}."),
                hint: Some(Hint::run("anima cloud account options")),
            });
        }
        invocation.output.data(&offer, |offer| {
            if self.location.is_some() {
                sizes(offer)
            } else {
                choices(
                    "LOCATION",
                    offer.locations.iter().map(|one| (&one.id, &one.name)),
                )
            }
        })?;
        if self.location.is_none() {
            invocation
                .output
                .note("Give --location to see its types, prices and images.");
            return Ok(());
        }
        let images: Vec<String> = (offer.images.iter())
            .map(|one| format!("{} ({})", one.id, one.name))
            .collect();
        invocation
            .output
            .note(&format!("Images: {}.", images.join(", ")));
        let keys: Vec<String> = (offer.ssh_keys.iter())
            .map(|one| format!("{} ({})", one.id, one.name))
            .collect();
        if !keys.is_empty() {
            invocation
                .output
                .note(&format!("SSH keys: {}.", keys.join(", ")));
        }
        Ok(())
    }
}

fn choices<'a>(
    header: &'static str,
    rows: impl Iterator<Item = (&'a String, &'a String)>,
) -> Table {
    let mut table = Table::new(vec![header, "NAME"]);
    for (id, name) in rows {
        table.row(vec![id.as_str().into(), name.as_str().into()]);
    }
    table
}

fn sizes(offer: &Offer) -> Table {
    let mut table = Table::new(vec!["TYPE", "CPU", "MEMORY", "DISK", "PRICE BEFORE TAX"]);
    for one in &offer.types {
        table.row(vec![
            one.id.as_str().into(),
            one.cores.to_string().into(),
            format!("{} MB", one.memory_mb).into(),
            format!("{} GB", one.disk_gb).into(),
            offer.price(one).into(),
        ]);
    }
    table
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Offer, Options};

    fn all() -> Options {
        serde_json::from_value(json!({
            "currency": "EUR",
            "locations": [{ "id": "a", "name": "A" }, { "id": "b", "name": "B" }],
            "types": [
                { "id": "both", "name": "both", "cores": 2, "memoryMb": 4096, "diskGb": 40,
                  "prices": [{ "location": "a", "hourly": 0.0066, "monthly": 4.0 },
                             { "location": "b", "hourly": null, "monthly": null }] },
                { "id": "only-a", "name": "only-a", "cores": 1, "memoryMb": 1024, "diskGb": 0,
                  "prices": [{ "location": "a", "hourly": 0.01, "monthly": null }] },
            ],
            "images": [{ "id": "u", "name": "Ubuntu", "location": null },
                       { "id": "d", "name": "Debian", "location": "a" }],
            "sshKeys": [],
        }))
        .unwrap()
    }

    #[test]
    fn cvm_030_types_and_images_are_those_of_the_place_with_its_price() {
        let none = Offer::of(all(), None);
        assert_eq!((none.locations.len(), none.types.len()), (2, 0));
        let here = Offer::of(all(), Some("a"));
        assert_eq!((here.types.len(), here.images.len()), (2, 2));
        assert_eq!(
            here.price(&here.types[0]),
            "0.0066 EUR an hour, 4.00 EUR a month"
        );
        assert_eq!(here.price(&here.types[1]), "0.0100 EUR an hour");
        let there = Offer::of(all(), Some("b"));
        assert_eq!((there.types.len(), there.images.len()), (1, 1));
        assert!(there.price(&there.types[0]).contains("does not say"));
    }
}
