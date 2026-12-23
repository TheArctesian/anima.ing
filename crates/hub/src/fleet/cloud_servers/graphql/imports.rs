//! The import of servers that an account has already (K1; CVM-033). An import gives the hub the
//! power to delete a server that a person made, and its install code is a secret, so only a
//! signed-in person imports one.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, ID, InputObject, Object, Result, dataloader::DataLoader};
use chrono::{DateTime, Utc};

use super::{account_id, types::CloudServer};
use crate::{
    api_errors::{internal, schema_dependency},
    fleet::{
        access::{Authenticated, operator_only},
        cloud_servers::{
            CloudServers, Error,
            importing::{Found, Imported, Install},
            model::suggested,
            providers::ServerState,
        },
        devices::{Device, DevicesById},
        link::graphql::Record,
    },
};

/// How a server of an account is, as its provider says.
#[derive(Clone, Copy, PartialEq, Eq, Enum)]
#[graphql(remote = "ServerState")]
pub enum CloudFoundServerState {
    /// It is being made or started.
    Starting,
    Running,
    Off,
    /// It is being deleted, or the provider reports a fault.
    Other,
}

/// K1 `CloudFoundServer`: a server of an account that is not in Anima.
pub struct CloudFoundServer(Found);

#[Object]
impl CloudFoundServer {
    /// The ID at the provider, which `importCloudServer` takes.
    async fn id(&self) -> &str {
        &self.0.server.id
    }

    /// The name at the provider.
    async fn name(&self) -> &str {
        &self.0.server.name
    }

    /// A name that `importCloudServer` takes.
    async fn suggested_name(&self) -> String {
        suggested(&self.0.server.name)
    }

    async fn location(&self) -> &str {
        &self.0.server.location
    }

    #[graphql(name = "type")]
    async fn server_type(&self) -> &str {
        &self.0.server.server_type
    }

    async fn state(&self) -> CloudFoundServerState {
        self.0.server.state.into()
    }

    /// The public IPv4 address, when the provider says one.
    async fn address(&self) -> Option<&str> {
        self.0.server.address.as_deref()
    }

    /// The device that has this address already. The import then installs nothing.
    async fn device(&self, ctx: &Context<'_>) -> Result<Option<Device>> {
        let Some(id) = self.0.device else {
            return Ok(None);
        };
        schema_dependency::<DataLoader<DevicesById>>(ctx)?
            .load_one(id)
            .await
            .map_err(internal)
    }
}

#[derive(InputObject)]
pub struct ImportCloudServerInput {
    account: ID,
    /// The `id` of a `CloudFoundServer`, or the ID at the provider of an imported server that waits
    /// for its install, which gets a new code.
    server: String,
    /// 1 to 63 small letters, digits and hyphens; leave it out for the suggested name. The new
    /// device gets this name. The name at the provider stays.
    name: Option<String>,
}

/// K1 `CloudServerImport`.
pub struct CloudServerImport {
    server: CloudServer,
    install: Option<Install>,
}

#[Object]
impl CloudServerImport {
    async fn server(&self) -> &CloudServer {
        &self.server
    }

    /// What installs Anima on the server; null for a server that is a device already.
    async fn install(&self) -> Option<CloudServerInstall<'_>> {
        self.install.as_ref().map(CloudServerInstall)
    }
}

/// K1 `CloudServerInstall`: a person runs `line` on the server, as root or as a user with `sudo`.
/// It asks for `code`.
pub struct CloudServerInstall<'a>(&'a Install);

#[Object]
impl CloudServerInstall<'_> {
    /// Holds no secret.
    async fn line(&self) -> &str {
        &self.0.line
    }

    /// A secret that works once. The hub shows it only in this answer.
    async fn code(&self) -> &str {
        &self.0.code
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.0.expires
    }
}

#[derive(Default)]
pub struct ImportQuery;

#[Object(name = "CloudServerImportQuery")]
impl ImportQuery {
    /// The servers of the account at its provider that are not in Anima, by name.
    #[graphql(guard = "Authenticated")]
    async fn cloud_found_servers(
        &self,
        ctx: &Context<'_>,
        account: ID,
    ) -> Result<Vec<CloudFoundServer>> {
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let found = async {
            let account = cloud.account(account_id(&account)?).await?;
            cloud.found(&account).await
        };
        let found = found.await.map_err(Error::into_graphql)?;
        Ok(found.into_iter().map(CloudFoundServer).collect())
    }
}

#[derive(Default)]
pub struct ImportMutation;

#[Object(name = "CloudServerImportMutation")]
impl ImportMutation {
    /// Adds a server that the account has already. Nothing at the provider changes. The hub can
    /// then delete the server when a signed-in person asks. For a signed-in person, never an API
    /// key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn import_cloud_server(
        &self,
        ctx: &Context<'_>,
        input: ImportCloudServerInput,
    ) -> Result<CloudServerImport> {
        operator_only(ctx, "importCloudServer")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let imported = async {
            let account = cloud.account(account_id(&input.account)?).await?;
            let asked = (input.server.as_str(), input.name);
            let Imported { server, install } = cloud.import(&account, asked, by).await?;
            let server = CloudServer { account, server };
            Ok::<_, Error>(CloudServerImport { server, install })
        };
        imported.await.map_err(Error::into_graphql)
    }

    /// Takes an imported server out of the list. It stays at the provider and in Devices. For a
    /// signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn forget_cloud_server(&self, ctx: &Context<'_>, id: ID) -> Result<ID> {
        operator_only(ctx, "forgetCloudServer")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let forgotten = async {
            let wanted = id.parse().map_err(|_| Error::no_server())?;
            cloud.forget(wanted, by).await
        };
        forgotten.await.map_err(Error::into_graphql)?;
        Ok(id)
    }
}
