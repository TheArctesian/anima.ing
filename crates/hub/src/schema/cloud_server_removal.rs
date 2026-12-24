//! `deleteCloudServer`: the server at its provider, its place on the link and its device here.

use async_graphql::{Context, ID, Object, Result};

use super::device_removal::Removing;
use crate::{
    api_errors::{FieldError, internal, invalid, schema_dependency},
    fleet::{
        access::{Authenticated, person_only},
        cloud_servers::{CloudServers, Error},
        link::graphql::Record,
    },
};

const CONFIRM_RULE: &str = "Give the exact name of the server.";

#[derive(Default)]
pub struct CloudServerRemoval;

#[Object(name = "CloudServerRemovalMutation")]
impl CloudServerRemoval {
    /// Deletes a server with its disk at the provider, then takes it off the link and removes its
    /// device. `confirm` is its exact name. It cannot be undone. When the provider refuses,
    /// nothing is removed. Only a signed-in person deletes a server that was imported.
    #[graphql(guard = "Authenticated")]
    async fn delete_cloud_server(&self, ctx: &Context<'_>, id: ID, confirm: String) -> Result<ID> {
        let cloud = schema_dependency::<CloudServers>(ctx)?.clone();
        let wanted = id.parse().map_err(|_| Error::no_server().into_graphql())?;
        let server = cloud.server(wanted).await.map_err(Error::into_graphql)?;
        if server.name != confirm {
            return Err(invalid(&[FieldError::new("confirm", CONFIRM_RULE)]));
        }
        if server.is_imported() {
            person_only(ctx)?;
        }
        let by = Record::from_context(ctx)?;
        let device = server.device_id;
        // A client that goes away must not stop between the provider and the link.
        tokio::spawn(async move { cloud.remove(&server, by).await })
            .await
            .map_err(internal)?
            .map_err(Error::into_graphql)?;
        if let Some(device) = device {
            Removing::from_context(ctx)?.remove(device).await?;
        }
        Ok(id)
    }
}
