//! The cloud servers GraphQL part (K1; CVM-030). To connect an account takes its credentials, so
//! only a signed-in person does it; the servers are open to a key with `CLOUD_SERVERS` as well.
//! No answer holds a credential (LOG-007, MCP-004).

mod imports;
mod several;
mod types;

use async_graphql::{Context, ID, InputObject, Object, Result};
use zeroize::Zeroizing;

use super::{
    CloudServers, Error,
    accounts::{Connecting, NO_ACCOUNT},
    ending::Ending,
    limits::Limits,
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
pub use imports::{ImportMutation, ImportQuery};
pub use several::{SeveralMutation, SeveralQuery};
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
    /// What the provider showed, as it is: a token, a table of keys or the output of the command. The
    /// hub finds the values in it and keeps nothing else of it.
    #[graphql(secret)]
    pasted: Option<String>,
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
    /// When the hub deletes the server by itself; leave it out to keep the server.
    end: Option<CloudServerEndInput>,
}

/// When the hub deletes a server with its disk by itself, whichever comes first. With neither
/// value the server stays until it is deleted.
#[derive(Clone, Copy, Default, InputObject)]
pub struct CloudServerEndInput {
    /// 1 to 8760 hours from now.
    delete_after_hours: Option<i32>,
    /// 30 to 4320 minutes in which each minute used less than 5 percent of the processor, with
    /// no session, job or agent thread. A server that only waits for visitors is idle too.
    idle_minutes: Option<i32>,
}

impl From<CloudServerEndInput> for Ending {
    fn from(input: CloudServerEndInput) -> Self {
        Self {
            after_hours: input.delete_after_hours,
            idle_minutes: input.idle_minutes,
        }
    }
}

/// Both limits of an account; one that is left out is no limit.
#[derive(InputObject)]
pub struct CloudAccountLimitsInput {
    /// The most that a month of all servers together may cost, before tax, in the currency of the
    /// account.
    monthly: Option<f64>,
    /// The most servers at the same time, 1 to 1000.
    servers: Option<i32>,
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

    /// The servers that Anima made or a person imported in the connected accounts, the newest
    /// first.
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

    /// Replaces the limits that each new server of the account must keep. Servers that are there
    /// stay. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn set_cloud_account_limits(
        &self,
        ctx: &Context<'_>,
        id: ID,
        input: CloudAccountLimitsInput,
    ) -> Result<CloudAccount> {
        operator_only(ctx, "setCloudAccountLimits")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let limits = Limits {
            monthly: input.monthly,
            servers: input.servers,
        };
        let changed = async { cloud.limit(account_id(&id)?, limits, by).await };
        changed.await.map(CloudAccount).map_err(Error::into_graphql)
    }

    /// Replaces when the hub deletes the server by itself. An agent chooses that only when it
    /// makes the server. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn set_cloud_server_end(
        &self,
        ctx: &Context<'_>,
        id: ID,
        input: CloudServerEndInput,
    ) -> Result<CloudServer> {
        operator_only(ctx, "setCloudServerEnd")?;
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let changed = async {
            let id = id.parse().map_err(|_| Error::no_server())?;
            let server = cloud.end(id, input.into(), by).await?;
            let account = cloud.account(server.account_id).await?;
            Ok::<_, Error>(CloudServer { account, server })
        };
        changed.await.map_err(Error::into_graphql)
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
            let ending = input.end.unwrap_or_default().into();
            let order = ordered(input, account.provider)?;
            let server = cloud.make(&account, (order, ending), by).await?;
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
    let typed = Credentials::new(values);
    let credentials = match input.pasted.map(Zeroizing::new) {
        Some(text) => typed.or(Credentials::pasted(provider, &text)),
        None => typed,
    };
    Ok(Connecting {
        provider,
        label: input.label,
        credentials,
        replaces: input.replaces.as_ref().map(account_id).transpose()?,
    })
}

fn ordered(input: CreateCloudServerInput, provider: Provider) -> Result<Order, Error> {
    let kind = (input.location, input.server_type, input.size);
    Ok(Order {
        name: input.name,
        image: input.image,
        ssh_keys: input.ssh_keys,
        ..kind_of(provider, kind)?
    })
}

/// An order with a place and a size, and no name, image or key.
fn kind_of(
    provider: Provider,
    (location, server_type, size): (String, Option<String>, Option<CloudServerSizeInput>),
) -> Result<Order, Error> {
    let by_hand = provider.sized_by_hand();
    if by_hand && size.is_none() {
        return Err(Error::Input {
            field: "size",
            message: "Give the cores, the memory and the disk.",
        });
    }
    let server_type = server_type.unwrap_or_default();
    if by_hand != server_type.is_empty() {
        return Err(Error::Input {
            field: "type",
            message: "Give a type of cloudAccountOptions, or a size where there are no types.",
        });
    }
    Ok(Order {
        name: String::new(),
        location,
        server_type,
        image: String::new(),
        ssh_keys: Vec::new(),
        size: size.filter(|_| by_hand).map(|size| Size {
            cores: size.cores,
            memory_mb: size.memory_mb,
            disk_gb: size.disk_gb,
        }),
    })
}
