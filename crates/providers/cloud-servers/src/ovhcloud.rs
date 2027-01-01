//! `OVHcloud` Public Cloud: `https://eu.api.ovh.com/console`. The keys open an account, and one
//! of its projects holds the servers.

mod api;
mod instance;
mod offer;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use crate::{
    Caller, Choice, Connected, Credentials, Field, FirstBoot, Offer, Order, ProviderError, Server,
    ServerAccount, Started, error::clean, rest::part,
};
use api::Api;
use instance::Instance;

/// Projects that a refusal names.
const MOST_NAMED: usize = 10;

pub const FIELDS: &[Field] = &[
    Field {
        key: "endpoint",
        label: "Account region",
        secret: false,
        required: true,
        help: "Where the OVHcloud account was made. The keys work in that region only.",
        link: None,
        choices: &[
            Choice {
                value: "ovh-eu",
                label: "Europe",
            },
            Choice {
                value: "ovh-ca",
                label: "Canada and Asia-Pacific",
            },
            Choice {
                value: "ovh-us",
                label: "United States",
            },
        ],
        longest: 10,
        file: false,
    },
    Field::secret(
        "application_key",
        "Application key",
        "Make the three keys on the createToken page with these rights: GET /me, GET /cloud/project, and GET, POST and DELETE /cloud/project/*. Set the validity to Unlimited. For Canada the page is auth.ca.ovhcloud.com/api/createToken, for the United States auth.us.ovhcloud.com/api/createToken.",
    )
    .at("https://auth.eu.ovhcloud.com/api/createToken?GET=/me&GET=/cloud/project&GET=/cloud/project/*&POST=/cloud/project/*&DELETE=/cloud/project/*"),
    Field::secret(
        "application_secret",
        "Application secret",
        "The createToken page shows it with the application key.",
    ),
    Field::secret(
        "consumer_key",
        "Consumer key",
        "The createToken page shows it with the application key.",
    ),
    Field {
        key: "project",
        label: "Project ID",
        secret: false,
        required: false,
        help: "Only for an account with more than one Public Cloud project. The Control Panel shows the ID below the name of the project.",
        link: None,
        choices: &[],
        longest: 64,
        file: false,
    },
];

pub struct Ovhcloud<'a> {
    api: Api<'a>,
}

#[derive(Deserialize)]
struct Project {
    #[serde(rename = "project_id")]
    id: String,
    description: Option<String>,
    status: String,
}

impl Project {
    fn is_there(&self) -> bool {
        !matches!(self.status.as_str(), "deleted" | "deleting")
    }

    fn name(&self) -> String {
        self.description.as_deref().map_or_default(clean)
    }
}

impl<'a> Ovhcloud<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        Self {
            api: Api::new(credentials, caller),
        }
    }

    /// The path of `rest` in the project.
    fn path(&self, rest: &str) -> Result<String, ProviderError> {
        let project = self.api.credentials.get("project").ok_or_else(|| {
            ProviderError::Refused("Give the ID of the Public Cloud project.".to_owned())
        })?;
        Ok(format!("cloud/project/{}/{rest}", part(project)?))
    }

    async fn project(&self, id: &str) -> Result<Project, ProviderError> {
        self.api.get(&format!("cloud/project/{}", part(id)?)).await
    }

    /// The project of the form, or the only one of the account.
    async fn settled(&self) -> Result<Project, ProviderError> {
        if let Some(id) = self.api.credentials.get("project") {
            let project = match self.project(id).await {
                Err(ProviderError::NotFound) => None,
                other => Some(other?),
            };
            return project.filter(Project::is_there).ok_or_else(|| {
                ProviderError::Refused("The account has no project with this ID.".to_owned())
            });
        }
        let ids: Vec<String> = self.api.get("cloud/project").await?;
        let mut found = Vec::new();
        for id in &ids {
            let project = self.project(id).await?;
            if project.is_there() {
                found.push(project);
            }
            if found.len() == MOST_NAMED {
                break;
            }
        }
        if found.len() > 1 {
            let names: Vec<String> = (found.iter())
                .map(|one| format!("{} ({})", one.id, one.name()))
                .collect();
            return Err(ProviderError::Refused(format!(
                "The account has more than one project. Give the project ID of one of them: {}.",
                names.join(", ")
            )));
        }
        found.pop().ok_or_else(|| {
            ProviderError::Refused(
                "The account has no Public Cloud project. Make one in the Control Panel first."
                    .to_owned(),
            )
        })
    }
}

#[async_trait]
impl ServerAccount for Ovhcloud<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let project = self.settled().await?;
        if project.status == "suspended" {
            return Err(ProviderError::Refused(
                "OVHcloud suspended this project. The Control Panel says why.".to_owned(),
            ));
        }
        let name = project.name();
        let mut credentials = self.api.credentials.clone();
        credentials.set("project", project.id);
        Ok(Connected {
            label: if name.is_empty() {
                "OVHcloud".to_owned()
            } else {
                name
            },
            credentials,
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        self.sold().await
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let mut instances: Vec<Instance> = self.api.get(&self.path("instance")?).await?;
        instances.retain(Instance::is_there);
        // The list can leave the flavor out and give its identifier only.
        let names = if instances.iter().any(|one| one.flavor.is_none()) {
            self.flavor_names().await?
        } else {
            Vec::new()
        };
        Ok((instances.into_iter())
            .map(|one| one.server(&names))
            .collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let path = self.path(&format!("instance/{}", part(id)?))?;
        match self.api.get::<Instance>(&path).await {
            Ok(one) => Ok(one.is_there().then(|| one.server(&[]))),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        if order.ssh_keys.len() > 1 {
            return Err(ProviderError::Refused(
                "OVHcloud takes only one SSH key for a server.".to_owned(),
            ));
        }
        let flavor = self.flavor_in(&order.location, &order.server_type).await?;
        let image = self.image_in(&order.location, &order.image).await?;
        let mut body = json!({
            "name": order.name,
            "region": order.location,
            "flavorId": flavor,
            "imageId": image,
            "monthlyBilling": false,
            "userData": boot.user_data.as_str(),
        });
        if let Some(key) = order.ssh_keys.first() {
            body["sshKeyId"] = json!(key);
        }
        let made: Instance = self.api.post(&self.path("instance")?, &body).await?;
        Ok(Started {
            id: made.id,
            follow: String::new(),
        })
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let path = self.path(&format!("instance/{}", part(id)?))?;
        self.api.delete(&path).await
    }
}
