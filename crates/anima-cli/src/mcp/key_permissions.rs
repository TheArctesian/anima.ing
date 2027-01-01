//! What the API key of this run holds beyond its scope, so that the server lists a tool that
//! needs a permission only for a key that has it (R-335, task L1-5b).

use graphql_client::GraphQLQuery;

use super::catalogue::KeyPermission;
use crate::hub::{Hub, HubError};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/mcp/key_permissions.graphql",
    response_derives = "Debug"
)]
pub struct KeyPermissions;

/// The permissions that the hub says this key holds. A value that this program does not know
/// is left out: the program never offers a tool for it.
///
/// # Errors
/// [`HubError`] when the hub cannot be asked or refuses the question.
pub async fn held(hub: &Hub) -> Result<Vec<KeyPermission>, HubError> {
    let answer = hub
        .run::<KeyPermissions>(key_permissions::Variables)
        .await?;
    Ok(answer
        .key_permissions
        .into_iter()
        .filter_map(|permission| match permission {
            key_permissions::KeyPermission::DEVICE_POLICY => Some(KeyPermission::DevicePolicy),
            key_permissions::KeyPermission::DEVICE_LEASE => Some(KeyPermission::DeviceLease),
            key_permissions::KeyPermission::HOSTING_REQUEST => Some(KeyPermission::HostingRequest),
            key_permissions::KeyPermission::HOSTING_ROUTE_REQUEST => {
                Some(KeyPermission::HostingRouteRequest)
            }
            key_permissions::KeyPermission::HOSTING_DOMAIN_REQUEST => {
                Some(KeyPermission::HostingDomainRequest)
            }
            key_permissions::KeyPermission::HOSTING_ROUTE_REMOVAL_REQUEST => {
                Some(KeyPermission::HostingRouteRemovalRequest)
            }
            key_permissions::KeyPermission::APPLICATION_HISTORY => {
                Some(KeyPermission::ApplicationHistory)
            }
            key_permissions::KeyPermission::CATALOGUE_OVERRIDE_REQUEST => {
                Some(KeyPermission::CatalogueOverrideRequest)
            }
            key_permissions::KeyPermission::APPLICATION_CONFIGURATION => {
                Some(KeyPermission::ApplicationConfiguration)
            }
            key_permissions::KeyPermission::DEVICE_THRESHOLD_REQUEST => {
                Some(KeyPermission::DeviceThresholdRequest)
            }
            key_permissions::KeyPermission::CLOUD_SERVERS => Some(KeyPermission::CloudServers),
            key_permissions::KeyPermission::DNS => Some(KeyPermission::Dns),
            key_permissions::KeyPermission::Other(_) => None,
        })
        .collect())
}
