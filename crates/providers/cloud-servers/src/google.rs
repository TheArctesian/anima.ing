//! Google Compute Engine: `https://cloud.google.com/compute/docs/reference/rest/v1`. An account
//! here is one region of a project.

mod instance;
mod key;
mod offer;
mod order;
mod prices;
mod regions;

use async_trait::async_trait;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::{
    Caller, Connected, Credentials, Field, FieldFault, FirstBoot, Followed, Offer, Order,
    ProviderError, Server, ServerAccount, ServerState, Started,
    error::clean,
    rest::{Rest, part},
};
use instance::{Instance, Instances, Place};
use key::Key;

const KEY: &str = "key";

pub const FIELDS: &[Field] = &[
    Field {
        longest: 8000,
        file: true,
        ..Field::secret(
            KEY,
            "Service account key",
            "Turn on the Compute Engine API in the project, and the Cloud Billing API to see prices. In IAM, make a service account with the role Compute Instance Admin (v1). Under Keys, add a JSON key and give the downloaded file here. A new organization blocks keys until an administrator turns off the policy that disables the creation of service account keys.",
        )
        .at("https://console.cloud.google.com/iam-admin/serviceaccounts")
    },
    Field {
        secret: false,
        choices: regions::REGIONS,
        ..Field::secret(
            "region",
            "Region",
            "Servers are made in this region. Connect the account again for a different region.",
        )
    },
];

/// The two APIs with one token.
pub struct Api<'a> {
    rest: Rest<'a>,
    project: &'a str,
    token: Zeroizing<String>,
}

fn said(body: &Value) -> Option<&str> {
    body["error"]["message"].as_str()
}

impl Api<'_> {
    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        let path = format!("{}/{path}", self.project);
        self.rest.get(&self.token, &path).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &Value,
    ) -> Result<T, ProviderError> {
        let path = format!("{}/{path}", self.project);
        self.rest.post(&self.token, (&path, body)).await
    }

    async fn pages<T: DeserializeOwned>(
        &self,
        path: &str,
        next: fn(&T) -> Option<&str>,
    ) -> Result<Vec<T>, ProviderError> {
        let path = format!("{}/{path}", self.project);
        (self.rest)
            .cursor_pages(&self.token, (&path, "pageToken"), next)
            .await
    }

    async fn has_family(&self, family: &str) -> Result<(), ProviderError> {
        let path = format!(
            "{}/global/images/family/{family}?fields=name",
            offer::PUBLISHER
        );
        (self.rest.get::<Value>(&self.token, &path).await).map(|_| ())
    }

    async fn catalog(&self, path: &str) -> Result<Vec<prices::Skus>, ProviderError> {
        let catalog = Rest {
            caller: self.rest.caller,
            base: "https://cloudbilling.googleapis.com/v1",
            said,
        };
        catalog
            .cursor_pages(&self.token, (path, "pageToken"), prices::Skus::next)
            .await
    }

    async fn instance(&self, place: &Place<'_>) -> Result<Option<Instance>, ProviderError> {
        let path = format!("zones/{}/instances/{}", place.zone, place.number);
        match self.get(&path).await {
            Ok(found) => Ok(Some(found)),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Operation {
    name: String,
    target_id: Option<String>,
    status: String,
    error: Option<Faults>,
}

#[derive(Deserialize)]
struct Faults {
    #[serde(default)]
    errors: Vec<Fault>,
}

#[derive(Deserialize)]
struct Fault {
    #[serde(default)]
    message: String,
}

impl Operation {
    fn fault(&self) -> Option<ProviderError> {
        let faults = self.error.as_ref()?;
        let words = faults.errors.first().map_or("", |one| one.message.as_str());
        Some(ProviderError::Refused(clean(words)))
    }
}

pub struct Google<'a> {
    credentials: Credentials,
    key: Key,
    caller: &'a dyn Caller,
}

impl<'a> Google<'a> {
    /// # Errors
    /// The key is not the key file of a service account.
    pub fn open(credentials: Credentials, caller: &'a dyn Caller) -> Result<Self, FieldFault> {
        let key = Key::read(credentials.get(KEY).unwrap_or_default()).ok_or(FieldFault {
            key: KEY,
            rule: "must be the whole JSON key file of a service account",
        })?;
        Ok(Self {
            credentials,
            key,
            caller,
        })
    }

    fn region(&self) -> &str {
        self.credentials.get("region").unwrap_or_default()
    }

    async fn api(&self) -> Result<Api<'_>, ProviderError> {
        Ok(Api {
            rest: Rest {
                caller: self.caller,
                base: "https://compute.googleapis.com/compute/v1/projects",
                said,
            },
            project: &self.key.project,
            token: self.key.token(self.caller).await?,
        })
    }

    fn is_in_region(&self, zone: &str) -> bool {
        let rest = zone.strip_prefix(self.region());
        rest.is_some_and(|rest| rest.starts_with('-'))
    }
}

#[async_trait]
impl ServerAccount for Google<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let api = self.api().await?;
        match api.get("aggregated/instances?maxResults=1").await {
            Ok(Instances { .. }) => Ok(Connected {
                label: format!("{} {}", self.key.project, self.region()),
                credentials: self.credentials.clone(),
            }),
            Err(ProviderError::NotFound) => Err(ProviderError::NotAllowed(
                "Google does not have the project of the key.".to_owned(),
            )),
            Err(error) => Err(error),
        }
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        offer::read(&self.api().await?, self.region()).await
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let api = self.api().await?;
        let pages: Vec<Instances> = api
            .pages("aggregated/instances?maxResults=500", |page: &Instances| {
                page.next_page_token.as_deref()
            })
            .await?;
        Ok((pages.into_iter())
            .flat_map(|page| page.items.into_values())
            .flat_map(|zone| zone.instances)
            .map(Instance::server)
            .filter(|server| self.is_in_region(&server.location))
            .collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let place = Place::read(id)?;
        let found = self.api().await?.instance(&place).await?;
        Ok(found.map(Instance::server))
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let refused = |words: &str| Err(ProviderError::Refused(words.to_owned()));
        if !self.is_in_region(part(&order.location)?) {
            return refused("This account makes servers in its own region only.");
        }
        let Some(disk) = offer::disk_kind(part(&order.server_type)?) else {
            return refused("The type is not one of the offered types.");
        };
        if !offer::is_offered(&order.image) {
            return refused("The image is not one of the offered images.");
        }
        let body = order::body(order, boot, disk);
        let path = format!(
            "zones/{}/instances?requestId={}",
            order.location,
            order::request_id(&body)
        );
        let made: Operation = match self.api().await?.post(&path, &body).await {
            // Google took the order, so the server can exist when its answer is not readable.
            Err(ProviderError::Unexpected) => return Err(ProviderError::Unavailable),
            answer => answer?,
        };
        if let Some(fault) = made.fault() {
            return Err(fault);
        }
        let number = made.target_id.ok_or(ProviderError::Unavailable)?;
        Ok(Started {
            id: format!("{}.{number}", order.location),
            follow: made.name,
        })
    }

    /// `follow` is the name of the operation that makes the server: a zone with no room says so
    /// there and not at the order. It is empty for a server that was found by its name.
    async fn follow(&self, id: &str, follow: &str) -> Result<Followed, ProviderError> {
        let place = Place::read(id)?;
        let api = self.api().await?;
        if !follow.is_empty() {
            let path = format!("zones/{}/operations/{}", place.zone, part(follow)?);
            let operation: Operation = api.get(&path).await?;
            if let Some(fault) = operation.fault() {
                return Err(fault);
            }
            if operation.status != "DONE" {
                return Ok(Followed::Wait(follow.to_owned()));
            }
        }
        match api.instance(&place).await?.map(Instance::server) {
            None => Err(ProviderError::NotFound),
            Some(server) if server.state == ServerState::Running => Ok(Followed::Running),
            Some(_) => Ok(Followed::Wait(follow.to_owned())),
        }
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let place = Place::read(id)?;
        let api = self.api().await?;
        let Some(found) = api.instance(&place).await? else {
            return Ok(());
        };
        let path = format!("zones/{}/instances/{}", place.zone, place.number);
        if let Some(disk) = found.disk_that_stays() {
            // A server that Anima did not make can keep its disk. The next try deletes the two.
            let path = format!(
                "{path}/setDiskAutoDelete?autoDelete=true&deviceName={}",
                part(disk)?
            );
            let _: Operation = api.post(&path, &json!({})).await?;
            return Err(ProviderError::Busy);
        }
        let path = format!("{}/{path}", api.project);
        api.rest.delete(&api.token, &path).await
    }
}
