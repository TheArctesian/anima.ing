//! Azure Resource Manager with one token, inside one subscription.

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::{group::Group, machine::Machine};
use crate::{
    ProviderError,
    rest::{Rest, escaped},
};

pub const BASE: &str = "https://management.azure.com";
const COMPUTE: &str = "api-version=2024-07-01";
const NETWORK: &str = "api-version=2024-05-01";
const RESOURCES: &str = "api-version=2021-04-01";
/// More pages than any subscription has.
const MOST_PAGES: u32 = 50;
/// A resource group is made at most this many times when the provider has a fault.
const TRIES: u8 = 3;

pub struct Api<'a> {
    pub rest: Rest<'a>,
    pub subscription: &'a str,
    pub token: Zeroizing<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    value: Vec<T>,
    next_link: Option<String>,
}

pub fn said(body: &Value) -> Option<&str> {
    body["error"]["message"].as_str()
}

/// A name from outside as one part of a path. Azure takes parentheses and letters of any language
/// in the name of a resource group.
pub fn segment(name: &str) -> Result<String, ProviderError> {
    if name.is_empty() || name.contains('/') || name.bytes().all(|byte| byte == b'.') {
        return Err(ProviderError::NotFound);
    }
    Ok(escaped(name))
}

impl Api<'_> {
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        self.rest.get(&self.token, &self.within(path)).await
    }

    /// `None` when Azure does not have it.
    pub async fn find<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, ProviderError> {
        match self.get(path).await {
            Ok(found) => Ok(Some(found)),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Each row of each page. The address of a next page comes from outside, so it must be one of
    /// Azure: the token goes there.
    pub async fn all<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>, ProviderError> {
        let mut rows = Vec::new();
        let mut path = self.within(path);
        for _ in 0..MOST_PAGES {
            let page: Page<T> = self.rest.get(&self.token, &path).await?;
            rows.extend(page.value);
            let Some(next) = page.next_link.filter(|next| !next.is_empty()) else {
                break;
            };
            let next = next
                .strip_prefix(BASE)
                .and_then(|rest| rest.strip_prefix('/'));
            next.ok_or(ProviderError::Unexpected)?.clone_into(&mut path);
        }
        Ok(rows)
    }

    fn within(&self, path: &str) -> String {
        format!("subscriptions/{}/{path}", self.subscription)
    }

    /// Lets the subscription use servers and networks. A new subscription cannot before this, and
    /// for any other one it changes nothing.
    pub async fn register(&self) -> Result<(), ProviderError> {
        for name in ["Microsoft.Compute", "Microsoft.Network"] {
            let path = self.within(&format!("providers/{name}/register?{RESOURCES}"));
            let _: Value = self.rest.post(&self.token, (&path, &json!({}))).await?;
        }
        Ok(())
    }

    pub async fn machines(&self) -> Result<Vec<Machine>, ProviderError> {
        let path = "providers/Microsoft.Compute/virtualMachines";
        self.all(&format!("{path}?{COMPUTE}")).await
    }

    /// The machines with only their state, which the other list does not have.
    pub async fn states(&self) -> Result<Vec<Machine>, ProviderError> {
        let path = "providers/Microsoft.Compute/virtualMachines";
        self.all(&format!("{path}?{COMPUTE}&statusOnly=true")).await
    }

    pub async fn machine(&self, group: &str, name: &str) -> Result<Option<Machine>, ProviderError> {
        let path = machine_path(group, name)?;
        self.find(&format!("{path}?{COMPUTE}&$expand=instanceView"))
            .await
    }

    pub async fn change_machine(
        &self,
        (group, name): (&str, &str),
        change: &Value,
    ) -> Result<(), ProviderError> {
        let path = self.within(&format!("{}?{COMPUTE}", machine_path(group, name)?));
        self.rest.patch(&self.token, (&path, change)).await
    }

    pub async fn delete_machine(&self, group: &str, name: &str) -> Result<(), ProviderError> {
        let path = self.within(&format!("{}?{COMPUTE}", machine_path(group, name)?));
        self.rest.delete(&self.token, &path).await
    }

    pub async fn addresses<T: DeserializeOwned>(&self) -> Result<Vec<T>, ProviderError> {
        let path = "providers/Microsoft.Network/publicIPAddresses";
        self.all(&format!("{path}?{NETWORK}")).await
    }

    /// The groups that Anima made in the subscription.
    pub async fn groups(&self) -> Result<Vec<Group>, ProviderError> {
        let filter = escaped("tagName eq 'anima' and tagValue eq 'device'");
        self.all(&format!("resourcegroups?{RESOURCES}&$filter={filter}"))
            .await
    }

    pub async fn group(&self, name: &str) -> Result<Option<Group>, ProviderError> {
        let name = segment(name)?;
        self.find(&format!("resourcegroups/{name}?{RESOURCES}"))
            .await
    }

    /// The same call again makes no second group.
    pub async fn make_group(&self, name: &str, body: &Value) -> Result<(), ProviderError> {
        let path = self.within(&format!("resourcegroups/{}?{RESOURCES}", segment(name)?));
        let mut answer = Err(ProviderError::Unavailable);
        for _ in 0..TRIES {
            answer = (self.rest.put::<Value>(&self.token, (&path, body)).await).map(|_| ());
            if answer != Err(ProviderError::Unavailable) {
                break;
            }
        }
        answer
    }

    pub async fn delete_group(&self, name: &str) -> Result<(), ProviderError> {
        let path = self.within(&format!("resourcegroups/{}?{RESOURCES}", segment(name)?));
        self.rest.delete(&self.token, &path).await
    }

    pub async fn contents<T: DeserializeOwned>(
        &self,
        group: &str,
    ) -> Result<Vec<T>, ProviderError> {
        let group = segment(group)?;
        self.all(&format!("resourcegroups/{group}/resources?{RESOURCES}"))
            .await
    }

    pub async fn deploy(&self, group: &str, body: &Value) -> Result<(), ProviderError> {
        let path = self.within(&deployment_path(group)?);
        (self.rest.put::<Value>(&self.token, (&path, body)).await).map(|_| ())
    }

    pub async fn deployment<T: DeserializeOwned>(
        &self,
        group: &str,
    ) -> Result<Option<T>, ProviderError> {
        self.find(&deployment_path(group)?).await
    }

    pub async fn sizes<T: DeserializeOwned>(&self, region: &str) -> Result<Vec<T>, ProviderError> {
        let filter = escaped(&format!("location eq '{region}'"));
        let path = "providers/Microsoft.Compute/skus?api-version=2021-07-01";
        self.all(&format!("{path}&$filter={filter}")).await
    }

    /// The kinds of image that Ubuntu publishes under `offer`.
    pub async fn image_kinds<T: DeserializeOwned>(
        &self,
        region: &str,
        offer: &str,
    ) -> Result<Option<Vec<T>>, ProviderError> {
        self.find(&format!(
            "providers/Microsoft.Compute/locations/{region}/publishers/Canonical/artifacttypes/vmimage/offers/{offer}/skus?{COMPUTE}"
        ))
        .await
    }

    pub async fn keys<T: DeserializeOwned>(&self) -> Result<Vec<T>, ProviderError> {
        let path = "providers/Microsoft.Compute/sshPublicKeys";
        self.all(&format!("{path}?{COMPUTE}")).await
    }

    pub async fn key<T: DeserializeOwned>(
        &self,
        group: &str,
        name: &str,
    ) -> Result<Option<T>, ProviderError> {
        let (group, name) = (segment(group)?, segment(name)?);
        self.find(&format!(
            "resourceGroups/{group}/providers/Microsoft.Compute/sshPublicKeys/{name}?{COMPUTE}"
        ))
        .await
    }
}

fn machine_path(group: &str, name: &str) -> Result<String, ProviderError> {
    let (group, name) = (segment(group)?, segment(name)?);
    Ok(format!(
        "resourceGroups/{group}/providers/Microsoft.Compute/virtualMachines/{name}"
    ))
}

fn deployment_path(group: &str) -> Result<String, ProviderError> {
    let group = segment(group)?;
    Ok(format!(
        "resourcegroups/{group}/providers/Microsoft.Resources/deployments/anima?{RESOURCES}"
    ))
}
