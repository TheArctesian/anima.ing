//! Azure Virtual Machines: `https://learn.microsoft.com/rest/api/compute/virtual-machines`. An
//! account here is one region of a subscription.

mod api;
mod group;
mod machine;
mod offer;
mod prices;
mod regions;
mod template;

use std::collections::HashMap;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use crate::{
    Caller, Connected, Credentials, Field, FirstBoot, Followed, Offer, Order, ProviderError,
    Server, ServerAccount, ServerState, Started,
    rest::{Rest, part},
    token,
};
use api::Api;
use group::{Deployment, Resource};
use machine::{Machine, Place, PublicAddress};

pub const FIELDS: &[Field] = &[
    Field {
        secret: false,
        ..Field::secret(
            "tenant_id",
            "Directory (tenant) ID",
            "In App registrations, make a registration for Anima. Its overview shows this ID.",
        )
        .at("https://portal.azure.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade")
    },
    Field {
        secret: false,
        ..Field::secret(
            "client_id",
            "Application (client) ID",
            "The overview of the registration shows it too.",
        )
    },
    Field::secret(
        "client_secret",
        "Client secret",
        "Make it under Certificates & secrets. Azure shows the Value one time. It is not the Secret ID.",
    ),
    Field {
        secret: false,
        ..Field::secret(
            "subscription_id",
            "Subscription ID",
            "Open the subscription. Under Access control (IAM), give the registration the role Contributor.",
        )
        .at("https://portal.azure.com/#view/Microsoft_Azure_Billing/SubscriptionsBlade")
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

#[derive(Deserialize)]
struct PublicKey {
    properties: KeyText,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeyText {
    public_key: String,
}

pub struct Azure<'a> {
    credentials: Credentials,
    caller: &'a dyn Caller,
}

impl<'a> Azure<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        Self {
            credentials,
            caller,
        }
    }

    fn value(&self, key: &str) -> &str {
        self.credentials.get(key).unwrap_or_default()
    }

    async fn api(&self) -> Result<Api<'_>, ProviderError> {
        let tenant = part(self.value("tenant_id")).map_err(|_| ProviderError::SignIn)?;
        let url = format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token");
        let fields = [
            ("grant_type", "client_credentials"),
            ("client_id", self.value("client_id")),
            ("client_secret", self.value("client_secret")),
            ("scope", "https://management.azure.com/.default"),
        ];
        Ok(Api {
            subscription: part(self.value("subscription_id")).map_err(|_| ProviderError::SignIn)?,
            token: token::granted(self.caller, url, &fields).await?,
            rest: Rest {
                caller: self.caller,
                base: api::BASE,
                said: api::said,
            },
        })
    }

    /// Whether the server of `place` runs. Deletes what a failed deployment left, because Azure
    /// bills the address and the disk of it.
    async fn deployed(&self, group: &str) -> Result<bool, ProviderError> {
        let api = self.api().await?;
        let done = match api.deployment::<Deployment>(group).await? {
            Some(deployment) => deployment.is_done(),
            None => Err(ProviderError::Refused(
                "Azure made the resource group and did not get the order of the server.".to_owned(),
            )),
        };
        if let Err(error) = done {
            api.delete_group(group).await?;
            return Err(error);
        }
        done
    }
}

#[async_trait]
impl ServerAccount for Azure<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let api = self.api().await?;
        let checked = async {
            api.register().await?;
            api.machines().await
        };
        match checked.await {
            Ok(_) => Ok(Connected {
                label: format!("Azure {}", regions::name(self.value("region"))),
                credentials: self.credentials.clone(),
            }),
            // Azure does not show a subscription in which the registration has no role.
            Err(ProviderError::NotFound) => Err(ProviderError::NotAllowed(
                "Check the subscription ID, and give the registration the role Contributor on the subscription."
                    .to_owned(),
            )),
            Err(error) => Err(error),
        }
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        offer::read(&self.api().await?, self.value("region")).await
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let api = self.api().await?;
        let machines = api.machines().await?;
        let addresses: Vec<PublicAddress> = api.addresses().await?;
        let states: HashMap<String, ServerState> = (api.states().await?.iter())
            .map(|one| (one.id.to_lowercase(), one.state()))
            .collect();
        let groups = api.groups().await?;
        let mut servers: Vec<Server> = (groups.into_iter())
            .filter(|group| !machines.iter().any(|machine| group.holds(machine)))
            .filter_map(group::Group::unmade)
            .collect();
        servers.extend(machines.into_iter().filter_map(|machine| {
            let state = states.get(&machine.id.to_lowercase()).copied();
            machine.server(state.unwrap_or(ServerState::Other), &addresses)
        }));
        servers.retain(|server| server.location == self.value("region"));
        Ok(servers)
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let place = Place::read(id)?;
        let api = self.api().await?;
        let found: Option<Machine> = match &place {
            Place::Own { group, name } => api.machine(group, name).await?,
            Place::Other {
                group,
                name,
                number,
            } => (api.machine(group, name).await?).filter(|one| one.has_number(number)),
        };
        if let Some(machine) = found {
            let state = machine.state();
            return Ok(machine.server(state, &api.addresses().await?));
        }
        match place {
            Place::Own { group, .. } => {
                Ok((api.group(group).await?).and_then(group::Group::unmade))
            }
            Place::Other { .. } => Ok(None),
        }
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let refused = |words: &str| Err(ProviderError::Refused(words.to_owned()));
        if order.location != self.value("region") {
            return refused("This account makes servers in its own region only.");
        }
        if !offer::is_offered(part(&order.server_type)?) {
            return refused("The type is not one of the offered types.");
        }
        let Some(image) = offer::image(&order.image) else {
            return refused("The image is not one of the offered images.");
        };
        let api = self.api().await?;
        let key = match order.ssh_keys.first() {
            Some(id) => Some(public_key(&api, id).await?),
            None => None,
        };
        let group = group::name_of(order, boot);
        let body = template::deployment((order, boot), (&group, image), key.as_deref())?;
        let made = json!({ "location": order.location, "tags": group::tags(&group, &order.name) });
        api.make_group(&group, &made).await?;
        match api.deploy(&group, &body).await {
            Ok(()) => Ok(Started {
                id: format!("{group}/{}", order.name),
                follow: String::new(),
            }),
            // The order can have arrived. The group is there under the name of the server.
            Err(ProviderError::Unavailable | ProviderError::Unexpected) => {
                Err(ProviderError::Unavailable)
            }
            Err(error) => {
                // An empty group costs nothing, so the first error counts.
                let _ = api.delete_group(&group).await;
                Err(error)
            }
        }
    }

    async fn follow(&self, id: &str, follow: &str) -> Result<Followed, ProviderError> {
        if let Place::Own { group, .. } = Place::read(id)?
            && !self.deployed(group).await?
        {
            return Ok(Followed::Wait(follow.to_owned()));
        }
        match self.server(id).await? {
            None => Err(ProviderError::NotFound),
            Some(server) if server.state == ServerState::Running => Ok(Followed::Running),
            Some(_) => Ok(Followed::Wait(follow.to_owned())),
        }
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let api = self.api().await?;
        match Place::read(id)? {
            Place::Own { group, name } => delete_own(&api, group, name).await,
            Place::Other {
                group,
                name,
                number,
            } => delete_other(&api, (group, name), number).await,
        }
    }
}

async fn public_key(api: &Api<'_>, id: &str) -> Result<String, ProviderError> {
    let (group, name) = id.split_once('/').ok_or(ProviderError::NotFound)?;
    let key: Option<PublicKey> = api.key(group, name).await?;
    let text = key.map(|key| key.properties.public_key.trim().to_owned());
    text.filter(|text| text.starts_with("ssh-"))
        .ok_or_else(|| ProviderError::Refused("Azure does not have the SSH key.".to_owned()))
}

/// Deletes the whole group, unless the person put something of their own in it.
async fn delete_own(api: &Api<'_>, group: &str, name: &str) -> Result<(), ProviderError> {
    let Some(found) = api.group(group).await? else {
        return Ok(());
    };
    let resources: Vec<Resource> = api.contents(group).await?;
    let stranger = group::stranger(&resources, name);
    if !found.is_of(name) || stranger.is_some() {
        let what = stranger.map_or_else(String::new, |what| format!(" ({what})"));
        return Err(ProviderError::Refused(format!(
            "The resource group {group} has something that Anima did not make{what}. Move it to a different group, or delete the group at Azure."
        )));
    }
    api.delete_group(group).await
}

/// Deletes a server that Anima did not make, with its disk. Azure keeps the disk by default, so
/// the first try changes that and the next one deletes the two.
async fn delete_other(
    api: &Api<'_>,
    (group, name): (&str, &str),
    number: &str,
) -> Result<(), ProviderError> {
    let found = api.machine(group, name).await?;
    let Some(machine) = found.filter(|one| one.has_number(number)) else {
        return Ok(());
    };
    if machine.deletes_its_disk() {
        return api.delete_machine(group, name).await;
    }
    let change =
        json!({ "properties": { "storageProfile": { "osDisk": { "deleteOption": "Delete" } } } });
    api.change_machine((group, name), &change).await?;
    Err(ProviderError::Busy)
}
