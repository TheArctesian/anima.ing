//! Hetzner Cloud: `https://docs.hetzner.cloud`. A token opens one project.

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    Caller, Connected, Credentials, Field, FirstBoot, Image, Location, Offer, Order, Price,
    ProviderError, Server, ServerAccount, ServerState, ServerType, SshKey, Started,
    rest::{Rest, part},
};

pub const FIELDS: &[Field] = &[Field::secret(
    "token",
    "API token",
    "In the Hetzner Console, open the project, then Security and API tokens. Make a token with Read & Write.",
)
.at("https://console.hetzner.com/projects")];

pub struct Hetzner<'a> {
    credentials: Credentials,
    rest: Rest<'a>,
}

#[derive(Deserialize)]
struct Page<T> {
    #[serde(
        alias = "servers",
        alias = "server_types",
        alias = "locations",
        alias = "images",
        alias = "ssh_keys"
    )]
    rows: Vec<T>,
    meta: Option<Meta>,
}

#[derive(Deserialize)]
struct Meta {
    pagination: Pagination,
}

#[derive(Deserialize)]
struct Pagination {
    next_page: Option<u32>,
}

#[derive(Deserialize)]
struct Named {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct RawLocation {
    name: String,
    city: String,
}

#[derive(Deserialize)]
struct RawType {
    name: String,
    description: String,
    cores: u32,
    memory: f64,
    disk: u32,
    architecture: String,
    prices: Vec<RawPrice>,
    #[serde(default)]
    locations: Vec<TypeLocation>,
}

/// Where the type can be ordered now, and whether it is on its way out.
#[derive(Deserialize)]
struct TypeLocation {
    name: String,
    deprecation: Option<Value>,
    available: Option<bool>,
}

#[derive(Deserialize)]
struct RawPrice {
    location: String,
    price_hourly: Amount,
    price_monthly: Amount,
}

#[derive(Deserialize)]
struct Amount {
    net: String,
}

#[derive(Deserialize)]
struct RawImage {
    name: Option<String>,
    description: String,
    os_flavor: String,
    architecture: String,
}

#[derive(Deserialize)]
struct OneServer {
    server: RawServer,
}

#[derive(Deserialize)]
struct RawServer {
    id: u64,
    name: String,
    status: String,
    server_type: TypeName,
    location: Option<PlaceName>,
    datacenter: Option<Datacenter>,
    public_net: Option<PublicNet>,
}

#[derive(Deserialize)]
struct TypeName {
    name: String,
}

#[derive(Deserialize)]
struct PlaceName {
    name: String,
}

#[derive(Deserialize)]
struct Datacenter {
    location: PlaceName,
}

#[derive(Deserialize)]
struct PublicNet {
    ipv4: Option<Ipv4>,
}

#[derive(Deserialize)]
struct Ipv4 {
    ip: String,
}

fn said(body: &Value) -> Option<&str> {
    body["error"]["message"].as_str()
}

impl<'a> Hetzner<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        let rest = Rest {
            caller,
            base: "https://api.hetzner.cloud/v1",
            said,
        };
        Self { credentials, rest }
    }

    fn token(&self) -> &str {
        self.credentials.get("token").unwrap_or_default()
    }

    async fn all<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<Vec<T>, ProviderError> {
        let more = |page: &Page<T>, _: u32| {
            (page.meta.as_ref()).is_some_and(|meta| meta.pagination.next_page.is_some())
        };
        let pages = self.rest.pages(self.token(), path, more).await?;
        Ok(pages.into_iter().flat_map(|page| page.rows).collect())
    }
}

#[async_trait]
impl ServerAccount for Hetzner<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let _: Page<Named> = self.rest.get(self.token(), "servers?per_page=1").await?;
        Ok(Connected {
            label: "Hetzner Cloud".to_owned(),
            credentials: self.credentials.clone(),
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        let locations: Vec<RawLocation> = self.all("locations?per_page=50").await?;
        let types: Vec<RawType> = self.all("server_types?per_page=50").await?;
        let images: Vec<RawImage> = self
            .all("images?type=system&status=available&architecture=x86&per_page=50")
            .await?;
        let keys: Vec<Named> = self.all("ssh_keys?per_page=50").await?;
        Ok(Offer {
            currency: "EUR".to_owned(),
            locations: (locations.into_iter())
                .map(|one| Location {
                    id: one.name,
                    name: one.city,
                })
                .collect(),
            types: types.into_iter().filter_map(server_type).collect(),
            images: images.into_iter().filter_map(image).collect(),
            ssh_keys: (keys.into_iter())
                .map(|key| SshKey {
                    id: key.id.to_string(),
                    name: key.name,
                })
                .collect(),
        })
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let servers: Vec<RawServer> = self.all("servers?per_page=50").await?;
        Ok(servers.into_iter().map(server).collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let path = format!("servers/{}", part(id)?);
        match self.rest.get::<OneServer>(self.token(), &path).await {
            Ok(one) => Ok(Some(server(one.server))),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let keys: Vec<u64> = (order.ssh_keys.iter())
            .filter_map(|key| key.parse().ok())
            .collect();
        let body = json!({
            "name": order.name,
            "location": order.location,
            "server_type": order.server_type,
            "image": order.image,
            "ssh_keys": keys,
            "user_data": boot.user_data.as_str(),
            "labels": { "anima.ing/device": "joining" },
            "start_after_create": true,
        });
        let made: OneServer = self.rest.post(self.token(), ("servers", &body)).await?;
        Ok(Started {
            id: made.server.id.to_string(),
            follow: String::new(),
        })
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let path = format!("servers/{}", part(id)?);
        self.rest.delete(self.token(), &path).await
    }
}

/// `None` for an ARM type, and for a type that no location sells now.
fn server_type(raw: RawType) -> Option<ServerType> {
    if raw.architecture != "x86" {
        return None;
    }
    let sold = |location: &str| {
        raw.locations.is_empty()
            || raw.locations.iter().any(|one| {
                one.name == location && one.deprecation.is_none() && one.available != Some(false)
            })
    };
    let prices: Vec<Price> = (raw.prices.iter())
        .filter(|price| sold(&price.location))
        .map(|price| Price {
            location: price.location.clone(),
            hourly: price.price_hourly.net.parse().ok(),
            monthly: price.price_monthly.net.parse().ok(),
        })
        .collect();
    (!prices.is_empty()).then(|| ServerType {
        id: raw.name,
        name: raw.description,
        cores: raw.cores,
        memory_mb: megabytes(raw.memory),
        disk_gb: raw.disk,
        prices,
    })
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is held between 0 and the largest u32 first"
)]
fn megabytes(gigabytes: f64) -> u32 {
    (gigabytes * 1024.0).clamp(0.0, f64::from(u32::MAX)) as u32
}

fn image(raw: RawImage) -> Option<Image> {
    let stock = matches!(raw.os_flavor.as_str(), "ubuntu" | "debian");
    let id = raw.name.filter(|_| stock && raw.architecture == "x86")?;
    Some(Image {
        id,
        name: raw.description,
        location: None,
    })
}

fn server(raw: RawServer) -> Server {
    let place = raw
        .location
        .or(raw.datacenter.map(|center| center.location));
    Server {
        id: raw.id.to_string(),
        name: raw.name,
        state: match raw.status.as_str() {
            "running" => ServerState::Running,
            "off" => ServerState::Off,
            "initializing" | "starting" | "rebuilding" | "migrating" => ServerState::Starting,
            _ => ServerState::Other,
        },
        location: place.map_or_default(|place| place.name),
        server_type: raw.server_type.name,
        address: raw.public_net.and_then(|net| net.ipv4).map(|ipv4| ipv4.ip),
    }
}
