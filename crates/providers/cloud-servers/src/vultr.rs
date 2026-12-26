//! Vultr: `https://www.vultr.com/api`. A key opens one account.

use std::collections::BTreeMap;

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    Caller, Connected, Credentials, Field, FirstBoot, Image, Location, Offer, Order, Price,
    ProviderError, Server, ServerAccount, ServerState, ServerType, SshKey, Started,
    error::clean,
    rest::{Rest, part},
};

pub const FIELDS: &[Field] = &[Field::secret(
    "api_key",
    "API key",
    "In the Vultr portal, open Account and API, and enable the API. If Access Control limits the addresses, add the address of your hub.",
)
.at("https://my.vultr.com/settings/#settingsapi")];

pub struct Vultr<'a> {
    credentials: Credentials,
    rest: Rest<'a>,
}

#[derive(Deserialize)]
struct Page<T> {
    #[serde(
        alias = "instances",
        alias = "regions",
        alias = "plans",
        alias = "os",
        alias = "ssh_keys"
    )]
    rows: Vec<T>,
    meta: Option<Meta>,
}

impl<T> Page<T> {
    fn next(&self) -> Option<&str> {
        self.meta.as_ref()?.links.as_ref()?.next.as_deref()
    }
}

#[derive(Deserialize)]
struct Meta {
    links: Option<Links>,
}

#[derive(Deserialize)]
struct Links {
    /// Empty on the last page.
    next: Option<String>,
}

#[derive(Deserialize)]
struct OneAccount {
    account: RawAccount,
}

#[derive(Deserialize)]
struct RawAccount {
    name: String,
}

#[derive(Deserialize)]
struct RawRegion {
    id: String,
    city: String,
}

#[derive(Deserialize)]
struct RawPlan {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    vcpu_count: u32,
    ram: u32,
    disk: u32,
    #[serde(flatten)]
    cost: Cost,
    /// The regions with a price of their own.
    #[serde(default)]
    location_cost: BTreeMap<String, Cost>,
    locations: Vec<String>,
    gpu_brand: Option<String>,
    storage_type: Option<String>,
    deploy_ondemand: Option<bool>,
}

#[derive(Clone, Copy, Deserialize)]
struct Cost {
    hourly_cost: Option<f64>,
    monthly_cost: Option<f64>,
}

#[derive(Deserialize)]
struct RawOs {
    id: u32,
    name: String,
    arch: String,
    family: String,
}

#[derive(Deserialize)]
struct RawKey {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct OneInstance {
    instance: RawInstance,
}

#[derive(Deserialize)]
struct RawInstance {
    id: String,
    label: String,
    #[serde(default)]
    hostname: String,
    region: String,
    plan: String,
    main_ip: Option<String>,
    status: String,
    power_status: String,
    server_status: String,
}

fn said(body: &Value) -> Option<&str> {
    body["error"].as_str()
}

impl<'a> Vultr<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        let rest = Rest {
            caller,
            base: "https://api.vultr.com/v2",
            said,
        };
        Self { credentials, rest }
    }

    fn key(&self) -> &str {
        self.credentials.get("api_key").unwrap_or_default()
    }

    async fn all<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>, ProviderError> {
        let pages = (self.rest)
            .cursor_pages(self.key(), (path, "cursor"), Page::<T>::next)
            .await?;
        Ok(pages.into_iter().flat_map(|page| page.rows).collect())
    }

    /// `None` when the key has no right to read the account, which a server does not need.
    async fn account_name(&self) -> Option<String> {
        let one: OneAccount = self.rest.get(self.key(), "account").await.ok()?;
        Some(clean(&one.account.name)).filter(|name| !name.is_empty())
    }
}

#[async_trait]
impl ServerAccount for Vultr<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let _: Page<RawInstance> = self.rest.get(self.key(), "instances?per_page=1").await?;
        let name = self.account_name().await;
        Ok(Connected {
            label: name.unwrap_or_else(|| "Vultr".to_owned()),
            credentials: self.credentials.clone(),
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        let regions: Vec<RawRegion> = self.all("regions?per_page=100").await?;
        let plans: Vec<RawPlan> = self.all("plans?per_page=100").await?;
        let systems: Vec<RawOs> = self.all("os?per_page=100").await?;
        let keys: Vec<RawKey> = self.all("ssh-keys?per_page=100").await?;
        Ok(Offer {
            currency: "USD".to_owned(),
            locations: (regions.into_iter())
                .map(|region| Location {
                    id: region.id,
                    name: region.city,
                })
                .collect(),
            types: plans.into_iter().filter_map(server_type).collect(),
            images: systems.into_iter().filter_map(image).collect(),
            ssh_keys: (keys.into_iter())
                .map(|key| SshKey {
                    id: key.id,
                    name: key.name,
                })
                .collect(),
        })
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let instances: Vec<RawInstance> = self.all("instances?per_page=100").await?;
        Ok(instances.into_iter().map(server).collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let path = format!("instances/{}", part(id)?);
        match self.rest.get::<OneInstance>(self.key(), &path).await {
            Ok(one) => Ok(Some(server(one.instance))),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let system: u32 = (order.image.parse())
            .map_err(|_| ProviderError::Refused("The image is not one of Vultr.".to_owned()))?;
        let body = json!({
            "label": order.name,
            "hostname": order.name,
            "region": order.location,
            "plan": order.server_type,
            "os_id": system,
            "sshkey_id": order.ssh_keys,
            "user_data": STANDARD.encode(boot.user_data.as_bytes()),
            "tags": ["anima"],
        });
        let made: OneInstance = self.rest.post(self.key(), ("instances", &body)).await?;
        Ok(Started {
            id: made.instance.id,
            follow: String::new(),
        })
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let path = format!("instances/{}", part(id)?);
        self.rest.delete(self.key(), &path).await
    }
}

/// `None` for a plan that an [`Order`] cannot make into a server that installs Anima.
fn server_type(raw: RawPlan) -> Option<ServerType> {
    let gpu = raw.gpu_brand.is_some_and(|brand| brand != "none");
    let special = matches!(raw.kind.as_str(), "vcg" | "vdm");
    // The disk of a VX1 plan is block storage, which is ordered and paid for apart.
    let no_disk = raw.storage_type.is_some_and(|kind| kind != "local_storage");
    // The free plan is only for accounts that Vultr admits; a `-v6` plan has no IPv4 address.
    let limited = raw.id.ends_with("-free") || raw.id.ends_with("-v6");
    if gpu || special || no_disk || limited || raw.deploy_ondemand == Some(false) {
        return None;
    }
    let prices: Vec<Price> = (raw.locations.into_iter())
        .map(|location| {
            let cost = raw.location_cost.get(&location).unwrap_or(&raw.cost);
            Price {
                hourly: cost.hourly_cost,
                monthly: cost.monthly_cost,
                location,
            }
        })
        .collect();
    (!prices.is_empty()).then(|| ServerType {
        name: raw.id.clone(),
        id: raw.id,
        cores: raw.vcpu_count,
        memory_mb: raw.ram,
        disk_gb: raw.disk,
        prices,
    })
}

fn image(raw: RawOs) -> Option<Image> {
    let stock = matches!(raw.family.as_str(), "ubuntu" | "debian") && raw.arch == "x64";
    stock.then(|| Image {
        id: raw.id.to_string(),
        name: raw.name,
        location: None,
    })
}

fn server(raw: RawInstance) -> Server {
    let state = state(&raw);
    let named = !raw.label.is_empty();
    Server {
        id: raw.id,
        name: if named { raw.label } else { raw.hostname },
        state,
        location: raw.region,
        server_type: raw.plan,
        address: (raw.main_ip).filter(|address| !address.is_empty() && address != "0.0.0.0"),
    }
}

/// `status` is of the subscription: it is active, and the power is on, while the system still
/// installs.
fn state(raw: &RawInstance) -> ServerState {
    let each = (
        raw.status.as_str(),
        raw.server_status.as_str(),
        raw.power_status.as_str(),
    );
    match each {
        ("pending" | "installing", ..) | ("active", "installingbooting" | "isomounting", _) => {
            ServerState::Starting
        }
        ("active", "ok" | "none", "running") => ServerState::Running,
        ("active", "ok" | "none", "stopped") => ServerState::Off,
        _ => ServerState::Other,
    }
}
