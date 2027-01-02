//! Several servers in one order (K1; CVM-034).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, ID, InputObject, Object, Result};
use uuid::Uuid;

use super::{
    CloudServerEndInput, CloudServerSizeInput, account_id, kind_of,
    types::{CloudAccount, CloudServer},
};
use crate::{
    api_errors::schema_dependency,
    fleet::{
        access::Authenticated,
        cloud_servers::{
            CloudServers, Error,
            providers::Order,
            several::{Asked, Confirmed, Line, LineState, Ordered, Plan, Wanted},
        },
        link::graphql::Record,
    },
};

/// Several servers of one kind, before a person confirms them.
#[derive(InputObject)]
pub struct CloudServersPlanInput {
    account: ID,
    /// The base of the names: `web` gives `web-1`, `web-2` and so on, the lowest numbers that are
    /// free. One server gets the base itself when that is free.
    name: String,
    /// 1 to 10.
    count: usize,
    location: String,
    /// The ID of a type; leave it out for a provider that is sized by hand.
    #[graphql(name = "type")]
    server_type: Option<String>,
    /// The size, only for a provider that is sized by hand.
    size: Option<CloudServerSizeInput>,
}

#[derive(InputObject)]
pub struct CreateCloudServersInput {
    /// The `order` of a `CloudServersPlan`. The same ID a second time gives the order that is
    /// there and makes nothing.
    order: ID,
    account: ID,
    /// The names of the plan, 1 to 10. Each device gets its name too.
    names: Vec<String>,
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
    /// When the hub deletes each server by itself; leave it out to keep them.
    end: Option<CloudServerEndInput>,
    /// The price of a month of all servers that the person confirmed: the `monthly` of the plan.
    /// The hub refuses the order when its own total is different. Null only when the plan has no
    /// price.
    monthly: Option<f64>,
}

/// What an order of several servers makes and costs. Nothing is written or ordered.
pub struct CloudServersPlan(Plan);

#[Object]
impl CloudServersPlan {
    /// The ID that `createCloudServers` takes. It can be used for one hour.
    async fn order(&self) -> ID {
        ID(self.0.order.to_string())
    }

    async fn account(&self) -> CloudAccount {
        CloudAccount(self.0.account.clone())
    }

    async fn names(&self) -> &[String] {
        &self.0.names
    }

    /// The price of a month of each server, before tax; null when the provider does not say it.
    async fn monthly_each(&self) -> Option<f64> {
        self.0.each
    }

    /// The price of a month of all these servers, before tax; null when the provider does not say
    /// it.
    async fn monthly(&self) -> Option<f64> {
        self.0.monthly()
    }

    /// Why the hub refuses the order now, for example a limit of the account; null when it takes
    /// it.
    async fn refusal(&self) -> Option<&str> {
        self.0.refusal.as_deref()
    }
}

/// Several servers that were ordered together.
pub struct CloudServersOrder(Ordered);

#[Object]
impl CloudServersOrder {
    async fn id(&self) -> ID {
        ID(self.0.id.to_string())
    }

    async fn account(&self) -> CloudAccount {
        CloudAccount(self.0.account.clone())
    }

    /// The price of a month of all its servers that the person confirmed; null when it was not
    /// known.
    async fn monthly(&self) -> Option<f64> {
        self.0.monthly
    }

    /// One line for each name, in the order of the names.
    async fn lines(&self) -> Vec<CloudServersOrderLine<'_>> {
        let account = &self.0.account;
        let lines = self.0.lines.iter();
        lines
            .map(|line| CloudServersOrderLine { account, line })
            .collect()
    }
}

pub struct CloudServersOrderLine<'a> {
    account: &'a crate::fleet::cloud_servers::model::Account,
    line: &'a Line,
}

#[Object]
impl CloudServersOrderLine<'_> {
    async fn name(&self) -> &str {
        &self.line.name
    }

    async fn state(&self) -> CloudServersOrderLineState {
        self.line.state.into()
    }

    /// The server; null when it was not made, or when it was deleted after that.
    async fn server(&self) -> Option<CloudServer> {
        let server = self.line.server.clone()?;
        Some(CloudServer {
            account: self.account.clone(),
            server,
        })
    }

    /// Why it is `REFUSED`.
    async fn fault(&self) -> Option<&str> {
        self.line.fault.as_deref()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
#[graphql(remote = "LineState")]
pub enum CloudServersOrderLineState {
    /// The hub did not send it to the provider yet.
    Waiting,
    /// The hub sent it to the provider one time, or it was deleted before that. `server` says how
    /// far it is.
    Ordered,
    /// It was not made and costs nothing. `retryCloudServers` orders it again.
    Refused,
}

#[derive(Default)]
pub struct SeveralQuery;

#[Object(name = "CloudSeveralServersQuery")]
impl SeveralQuery {
    /// What several servers of one kind are called and cost, and whether the account may have them.
    #[graphql(guard = "Authenticated")]
    async fn cloud_servers_plan(
        &self,
        ctx: &Context<'_>,
        input: CloudServersPlanInput,
    ) -> Result<CloudServersPlan> {
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let by = Record::from_context(ctx)?;
        let planned = async {
            let account = cloud.account(account_id(&input.account)?).await?;
            let kind = (input.location, input.server_type, input.size);
            let wanted = Wanted {
                base: input.name,
                count: input.count,
                kind: kind_of(account.provider, kind)?,
            };
            cloud.plan(&account, wanted, by).await
        };
        planned
            .await
            .map(CloudServersPlan)
            .map_err(Error::into_graphql)
    }

    /// An order of several servers of the last 30 days, with what became of each.
    #[graphql(guard = "Authenticated")]
    async fn cloud_servers_order(&self, ctx: &Context<'_>, id: ID) -> Result<CloudServersOrder> {
        let cloud = schema_dependency::<CloudServers>(ctx)?;
        let found = async { cloud.several(order_id(&id)?).await };
        found
            .await
            .map(CloudServersOrder)
            .map_err(Error::into_graphql)
    }
}

#[derive(Default)]
pub struct SeveralMutation;

#[Object(name = "CloudSeveralServersMutation")]
impl SeveralMutation {
    /// Orders several servers that install Anima and join this hub as devices. The provider bills
    /// each one to the account until it is deleted. All of them pass the limits of the account, or
    /// none is made. Follow it in `cloudServersOrder`.
    #[graphql(guard = "Authenticated")]
    async fn create_cloud_servers(
        &self,
        ctx: &Context<'_>,
        input: CreateCloudServersInput,
    ) -> Result<CloudServersOrder> {
        let cloud = schema_dependency::<CloudServers>(ctx)?.clone();
        let by = Record::from_context(ctx)?;
        let made = async {
            let account = cloud.account(account_id(&input.account)?).await?;
            let kind = (input.location, input.server_type, input.size);
            let kind = Order {
                image: input.image,
                ssh_keys: input.ssh_keys,
                ..kind_of(account.provider, kind)?
            };
            let confirmed = Confirmed {
                id: order_id(&input.order)?,
                asked: Asked::new(input.names, kind, input.end.unwrap_or_default().into())?,
                monthly: input.monthly,
            };
            cloud.order_several(&account, confirmed, by).await
        };
        made.await
            .map(CloudServersOrder)
            .map_err(Error::into_graphql)
    }

    /// Orders the `REFUSED` servers of an order again, at the price that the person confirmed. It
    /// never orders a server that was sent to the provider before.
    #[graphql(guard = "Authenticated")]
    async fn retry_cloud_servers(&self, ctx: &Context<'_>, order: ID) -> Result<CloudServersOrder> {
        let cloud = schema_dependency::<CloudServers>(ctx)?.clone();
        let by = Record::from_context(ctx)?;
        let made = async { cloud.order_again(order_id(&order)?, by).await };
        made.await
            .map(CloudServersOrder)
            .map_err(Error::into_graphql)
    }
}

fn order_id(id: &ID) -> Result<Uuid, Error> {
    id.parse().map_err(|_| Error::Input {
        field: "order",
        message: "Give the order of a cloudServersPlan.",
    })
}
