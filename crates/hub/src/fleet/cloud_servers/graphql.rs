//! The cloud servers GraphQL part (K1; CVM-030). To connect an account takes its credentials, so
//! only a signed-in person does it; the servers are open to a key with `CLOUD_SERVERS` as well.
//! No answer holds a credential (LOG-007, MCP-004).

mod types;

use async_graphql::{Context, ID, InputObject, Object, Result};
use zeroize::Zeroizing;

use super::{
    CloudServers, Error,
    accounts::{Connecting, NO_ACCOUNT},
    providers::{Credentials, Order, Provider, Size},
    store,
};
use crate::{
    api_errors::{internal, pool, schema_dependency},
    fleet::{
        access::{Authenticated, operator_only},
        link::graphql::Record,
    },
    ids::CloudAccountId,
};
pub use types::{CloudAccount, CloudAccountOptions, CloudProvider, CloudServer};

/// One value of the form of a provider.
#[derive(InputObject)]
pub struct CloudCredentialInput {
    /// The `key` of a `CloudProviderField`.
    key: String,
    #[graphql(secret)]
    value: String,
}

#[derive(InputObject)]
pub struct ConnectCloudAccountInput {
    /// The `key` of a `CloudProvider`.
    provider: String,
    /// Empty for the name that the provider gives the account.
    #[graphql(default)]
    label: String,
    #[graphql(secret)]
    credentials: Vec<CloudCredentialInput>,
    /// An account that gets these credentials in place of its own.
    replaces: Option<ID>,
}

#[derive(InputObject)]
pub struct CreateCloudServerInput {
    account: ID,
    /// 1 to 63 small letters, digits and hyphens. The device gets this name too.
    name: String,
    location: String,
    image: String,
    /// The ID of a type; leave it out for a provider that is sized by hand.
    #[graphql(name = "type")]
    server_type: Option<String>,
    /// The size, only for a provider that is sized by hand.
    size: Option<CloudServerSizeInput>,
    /// IDs of SSH keys of the account.
    #[graphql(default)]
    ssh_keys: Vec<String>,
}

#[derive(InputObject)]
pub struct CloudServerSizeInput {
    #[graphql(validator(minimum = 1, maximum = 256))]
    cores: u32,
    #[graphql(validator(minimum = 512, maximum = 4_194_304))]
    memory_mb: u32,
    #[graphql(validator(minimum = 5, maximum = 65_536))]
    disk_gb: u32,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "CloudServersQuery")]
impl Query {
    /// The providers that an account can be connected at, with the form of each.
    #[graphql(guard = "Authenticated")]
    async fn cloud_providers(&self) -> Vec<CloudProvider> {
        Provider::ALL.into_iter().map(CloudProvider).collect()
    }

    /// The connected accounts, by label.
    #[graphql(guard = "Authenticated")]
    async fn cloud_accounts(&self, ctx: &Context<'_>) -> Result<Vec<CloudAccount>> {
        let accounts = store::accounts(pool(ctx)?).await.map_err(internal)?;
        Ok(accounts.into_iter().map(CloudAccount).collect())
    }

    /// What the account can make now, as its provider says: types, places, images and prices.
    #[graphql(guard = "Authenticated")]
    async fn cloud_account_options(
        &self,
        ctx: &Context<'_>,
        account: ID,
    ) -> Result<CloudAccountOptions> {
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let offer = async {
            let account = cloud.account(account_id(&account)?).await?;
            cloud.offer(&account).await
        };
        offer
            .await
            .map(CloudAccountOptions)
            .map_err(Error::into_graphql)
    }

    /// The servers that Anima made in the connected accounts, the newest first.
    #[graphql(guard = "Authenticated")]
    async fn cloud_servers(&self, ctx: &Context<'_>) -> Result<Vec<CloudServer>> {
        let db = pool(ctx)?;
        let accounts = store::accounts(db).await.map_err(internal)?;
        let servers = store::servers(db).await.map_err(internal)?;
        let with_account = servers.into_iter().filter_map(|server| {
            let account = accounts.iter().find(|one| one.id == server.account_id)?;
            Some(CloudServer {
                account: account.clone(),
                server,
            })
        });
        Ok(with_account.collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "CloudServersMutation")]
impl Mutation {
    /// Checks the credentials at the provider and keeps them sealed in this hub. For a
    /// signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn connect_cloud_account(
        &self,
        ctx: &Context<'_>,
        input: ConnectCloudAccountInput,
    ) -> Result<CloudAccount> {
        operator_only(ctx, "connectCloudAccount")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let connected = async {
            let asked = connecting(input)?;
            cloud.connect(asked, by).await
        };
        connected
            .await
            .map(CloudAccount)
            .map_err(Error::into_graphql)
    }

    /// Forgets the account, its credentials and the list of its servers. The servers stay at the
    /// provider and in Devices. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn disconnect_cloud_account(&self, ctx: &Context<'_>, id: ID) -> Result<ID> {
        operator_only(ctx, "disconnectCloudAccount")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let gone = async { cloud.disconnect(account_id(&id)?, by).await };
        gone.await.map(|()| id).map_err(Error::into_graphql)
    }

    /// Orders a server that installs Anima and joins this hub as a device. The provider bills it
    /// to the account from now until it is deleted. Follow it in `cloudServers`.
    #[graphql(guard = "Authenticated")]
    async fn create_cloud_server(
        &self,
        ctx: &Context<'_>,
        input: CreateCloudServerInput,
    ) -> Result<CloudServer> {
        let cloud = schema_dependency::<CloudServers>(ctx)?.clone();
        let by = Record::from_context(ctx)?;
        // A client that goes away must not leave an order that the hub did not write down.
        let made = tokio::spawn(async move {
            let account = cloud.account(account_id(&input.account)?).await?;
            let order = ordered(input, account.provider)?;
            let server = cloud.make(&account, order, by).await?;
            Ok::<_, Error>(CloudServer { account, server })
        });
        made.await.map_err(internal)?.map_err(Error::into_graphql)
    }
}

fn account_id(id: &ID) -> Result<CloudAccountId, Error> {
    id.parse().map_err(|_| Error::NotFound(NO_ACCOUNT))
}

fn connecting(input: ConnectCloudAccountInput) -> Result<Connecting, Error> {
    let provider = Provider::from_key(&input.provider).ok_or(Error::Input {
        field: "provider",
        message: "That is not a provider that Anima knows (see cloudProviders).",
    })?;
    let values = input
        .credentials
        .into_iter()
        .map(|one| (one.key, Zeroizing::new(one.value)));
    Ok(Connecting {
        provider,
        label: input.label,
        credentials: Credentials::new(values),
        replaces: input.replaces.as_ref().map(account_id).transpose()?,
    })
}

fn ordered(input: CreateCloudServerInput, provider: Provider) -> Result<Order, Error> {
    let by_hand = provider.sized_by_hand();
    if by_hand && input.size.is_none() {
        return Err(Error::Input {
            field: "size",
            message: "Give the cores, the memory and the disk.",
        });
    }
    let server_type = input.server_type.unwrap_or_default();
    if by_hand != server_type.is_empty() {
        return Err(Error::Input {
            field: "type",
            message: "Give a type of cloudAccountOptions, or a size where there are no types.",
        });
    }
    Ok(Order {
        name: input.name,
        location: input.location,
        server_type,
        image: input.image,
        ssh_keys: input.ssh_keys,
        size: input.size.filter(|_| by_hand).map(|size| Size {
            cores: size.cores,
            memory_mb: size.memory_mb,
            disk_gb: size.disk_gb,
        }),
    })
}
