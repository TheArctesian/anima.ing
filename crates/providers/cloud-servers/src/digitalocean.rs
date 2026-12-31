//! `DigitalOcean`: `https://docs.digitalocean.com/reference/api`. A token opens one team.

use async_trait::async_trait;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    Caller, Connected, Credentials, Field, FirstBoot, Image, Location, Offer, Order, Price,
    ProviderError, Server, ServerAccount, ServerState, ServerType, SshKey, Started,
    error::clean,
    rest::{Rest, part},
};

pub const FIELDS: &[Field] = &[Field::secret(
    "token",
    "API token",
    "In the DigitalOcean Control Panel, open API and Tokens. Make a token that can read and write droplets and read SSH keys.",
)
.at("https://cloud.digitalocean.com/account/api/tokens")];

pub struct DigitalOcean<'a> {
    credentials: Credentials,
    rest: Rest<'a>,
}

#[derive(Deserialize)]
struct Page<T> {
    #[serde(
        alias = "droplets",
        alias = "regions",
        alias = "sizes",
        alias = "images",
        alias = "ssh_keys"
    )]
    rows: Vec<T>,
    links: Option<Links>,
}

#[derive(Deserialize)]
struct Links {
    pages: Option<Pages>,
}

#[derive(Deserialize)]
struct Pages {
    next: Option<String>,
}

#[derive(Deserialize)]
struct OneAccount {
    account: RawAccount,
}

#[derive(Deserialize)]
struct RawAccount {
    name: Option<String>,
    team: Option<Team>,
}

#[derive(Deserialize)]
struct Team {
    name: Option<String>,
}

#[derive(Deserialize)]
struct RawRegion {
    slug: String,
    name: String,
    available: bool,
}

#[derive(Deserialize)]
struct RawSize {
    slug: String,
    description: String,
    vcpus: u32,
    memory: u32,
    disk: u32,
    price_hourly: f64,
    price_monthly: f64,
    regions: Vec<String>,
    available: bool,
    gpu_info: Option<Value>,
}

#[derive(Deserialize)]
struct RawImage {
    slug: Option<String>,
    name: String,
    distribution: String,
    status: Option<String>,
}

#[derive(Deserialize)]
struct RawKey {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct OneDroplet {
    droplet: RawDroplet,
}

#[derive(Deserialize)]
struct RawDroplet {
    id: u64,
    name: String,
    status: String,
    size_slug: String,
    region: Option<RegionSlug>,
    networks: Option<Networks>,
}

#[derive(Deserialize)]
struct RegionSlug {
    slug: String,
}

#[derive(Deserialize)]
struct Networks {
    #[serde(default)]
    v4: Vec<Ipv4>,
}

#[derive(Deserialize)]
struct Ipv4 {
    ip_address: String,
    #[serde(rename = "type")]
    kind: String,
}

fn said(body: &Value) -> Option<&str> {
    body["message"].as_str()
}

impl<'a> DigitalOcean<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        let rest = Rest {
            caller,
            base: "https://api.digitalocean.com/v2",
            said,
        };
        Self { credentials, rest }
    }

    fn token(&self) -> &str {
        self.credentials.get("token").unwrap_or_default()
    }

    async fn all<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>, ProviderError> {
        let more = |page: &Page<T>, _: u32| {
            let pages = page.links.as_ref().and_then(|links| links.pages.as_ref());
            pages.is_some_and(|pages| pages.next.is_some())
        };
        let pages = self.rest.pages(self.token(), path, more).await?;
        Ok(pages.into_iter().flat_map(|page| page.rows).collect())
    }

    /// `None` when the token has no right to read the account, which a server does not need.
    async fn account_name(&self) -> Option<String> {
        let one: OneAccount = self.rest.get(self.token(), "account").await.ok()?;
        let team = one.account.team.and_then(|team| team.name);
        [team, one.account.name]
            .into_iter()
            .flatten()
            .map(|name| clean(&name))
            .find(|name| !name.is_empty())
    }
}

#[async_trait]
impl ServerAccount for DigitalOcean<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let _: Page<RawDroplet> = self.rest.get(self.token(), "droplets?per_page=1").await?;
        let name = self.account_name().await;
        Ok(Connected {
            label: name.unwrap_or_else(|| "DigitalOcean".to_owned()),
            credentials: self.credentials.clone(),
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        let regions: Vec<RawRegion> = self.all("regions?per_page=200").await?;
        let sizes: Vec<RawSize> = self.all("sizes?per_page=200").await?;
        let images: Vec<RawImage> = self.all("images?type=distribution&per_page=200").await?;
        let keys: Vec<RawKey> = self.all("account/keys?per_page=200").await?;
        let locations: Vec<Location> = (regions.into_iter())
            .filter(|region| region.available)
            .map(|region| Location {
                id: region.slug,
                name: region.name,
            })
            .collect();
        Ok(Offer {
            currency: "USD".to_owned(),
            types: (sizes.into_iter())
                .filter_map(|size| server_type(size, &locations))
                .collect(),
            locations,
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
        let droplets: Vec<RawDroplet> = self.all("droplets?per_page=200").await?;
        Ok(droplets.into_iter().map(server).collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let path = format!("droplets/{}", part(id)?);
        match self.rest.get::<OneDroplet>(self.token(), &path).await {
            Ok(one) => Ok(Some(server(one.droplet))),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// With no tag: a tag needs the scope `tag:create`, and a token without it could order nothing.
    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let keys: Vec<u64> = (order.ssh_keys.iter())
            .filter_map(|key| key.parse().ok())
            .collect();
        let body = json!({
            "name": order.name,
            "region": order.location,
            "size": order.server_type,
            "image": order.image,
            "ssh_keys": keys,
            "user_data": boot.user_data.as_str(),
        });
        let made: OneDroplet = self.rest.post(self.token(), ("droplets", &body)).await?;
        Ok(Started {
            id: made.droplet.id.to_string(),
            follow: String::new(),
        })
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let path = format!("droplets/{}", part(id)?);
        self.rest.delete(self.token(), &path).await
    }
}

/// `None` for a size with a GPU, and for a size that no open region sells now.
fn server_type(raw: RawSize, open: &[Location]) -> Option<ServerType> {
    if !raw.available || raw.gpu_info.is_some() || raw.slug.starts_with("gpu-") {
        return None;
    }
    let prices: Vec<Price> = (raw.regions.into_iter())
        .filter(|region| open.iter().any(|location| location.id == *region))
        .map(|location| Price {
            location,
            hourly: Some(raw.price_hourly),
            monthly: Some(raw.price_monthly),
        })
        .collect();
    (!prices.is_empty()).then(|| ServerType {
        name: format!("{} {}", raw.description, raw.slug),
        id: raw.slug,
        cores: raw.vcpus,
        memory_mb: raw.memory,
        disk_gb: raw.disk,
        prices,
    })
}

/// The slug of a stock image ends with its architecture; the images for GPUs have other slugs.
fn image(raw: RawImage) -> Option<Image> {
    let stock = matches!(raw.distribution.as_str(), "Ubuntu" | "Debian");
    let ready = raw.status.is_none_or(|status| status == "available");
    let id = raw
        .slug
        .filter(|slug| stock && ready && slug.ends_with("-x64"))?;
    Some(Image {
        id,
        name: format!("{} {}", raw.distribution, raw.name),
        location: None,
    })
}

fn server(raw: RawDroplet) -> Server {
    let addresses = raw.networks.map_or_default(|networks| networks.v4);
    Server {
        id: raw.id.to_string(),
        name: raw.name,
        state: match raw.status.as_str() {
            "active" => ServerState::Running,
            "new" => ServerState::Starting,
            "off" => ServerState::Off,
            _ => ServerState::Other,
        },
        location: raw.region.map_or_default(|region| region.slug),
        server_type: raw.size_slug,
        address: (addresses.into_iter())
            .find(|one| one.kind == "public")
            .map(|one| one.ip_address),
    }
}
