//! What the API says about providers, accounts, offers and servers.

use async_graphql::{Context, ID, Object, Result, SimpleObject, dataloader::DataLoader};
use chrono::{DateTime, Utc};

use crate::{
    api_errors::{internal, pool, schema_dependency},
    fleet::{
        cloud_servers::{
            CloudServers,
            limits::Standing,
            model::{self, AccountState, Stage},
            providers::{Field, Image, Offer, Price, Provider, ServerType, Setup},
            store,
        },
        devices::{Device, DevicesById},
    },
};

/// K1 `CloudProvider`.
pub struct CloudProvider(pub(super) Provider);

#[Object]
impl CloudProvider {
    /// What `connectCloudAccount` takes.
    async fn key(&self) -> &str {
        self.0.key()
    }

    async fn name(&self) -> &str {
        self.0.name()
    }

    async fn fields(&self) -> Vec<CloudProviderField> {
        self.0.fields().iter().map(CloudProviderField::of).collect()
    }

    async fn setups(&self) -> Vec<CloudProviderSetup> {
        self.0.setups().iter().map(CloudProviderSetup::of).collect()
    }

    /// Whether a new server gets cores, memory and disk by hand, and no type.
    async fn sized_by_hand(&self) -> bool {
        self.0.sized_by_hand()
    }
}

/// The shortest way to the credentials of a provider.
#[derive(SimpleObject)]
pub struct CloudProviderSetup {
    /// The value of a field with choices that this way is for; null for each value.
    choice: Option<&'static str>,
    /// The exact page; null for a server of your own, whose address the hub does not know.
    page: Option<&'static str>,
    steps: Vec<&'static str>,
    /// The names of the rights, as the provider writes them.
    rights: Vec<&'static str>,
    /// One line for the shell of the provider. It makes credentials with only these rights, and prints
    /// what `pasted` takes.
    command: Option<&'static str>,
}

impl CloudProviderSetup {
    fn of(setup: &Setup) -> Self {
        Self {
            choice: setup.choice,
            page: setup.page,
            steps: setup.steps.to_vec(),
            rights: setup.rights.to_vec(),
            command: setup.command,
        }
    }
}

/// One value that a person types to connect an account.
#[derive(SimpleObject)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the shape of K1: each flag is a field of the contract"
)]
pub struct CloudProviderField {
    key: &'static str,
    label: &'static str,
    /// The hub never shows it again.
    secret: bool,
    /// Whether the value is the text of a whole file.
    file: bool,
    required: bool,
    /// Whether the hub finds this value in `ConnectCloudAccountInput.pasted`.
    pasted: bool,
    /// Where to get it.
    help: &'static str,
    /// The page of the provider where it is made.
    link: Option<&'static str>,
    /// The only values, when there are some.
    choices: Vec<CloudFieldChoice>,
}

#[derive(SimpleObject)]
pub struct CloudFieldChoice {
    value: &'static str,
    label: &'static str,
}

impl CloudProviderField {
    fn of(field: &Field) -> Self {
        let choices = field.choices.iter().map(|choice| CloudFieldChoice {
            value: choice.value,
            label: choice.label,
        });
        Self {
            key: field.key,
            label: field.label,
            secret: field.secret,
            file: field.file,
            required: field.required,
            pasted: field.is_pasted(),
            help: field.help,
            link: field.link,
            choices: choices.collect(),
        }
    }
}

/// K1 `CloudAccount`: never its credentials.
pub struct CloudAccount(pub(super) model::Account);

impl CloudAccount {
    async fn standing(&self, ctx: &Context<'_>) -> Result<Standing> {
        let now = schema_dependency::<CloudServers>(ctx)?.clock.now();
        let standing = store::standing(pool(ctx)?, self.0.id, now).await;
        standing.map_err(internal)
    }
}

#[Object]
impl CloudAccount {
    async fn id(&self) -> ID {
        ID(self.0.id.to_string())
    }

    async fn provider(&self) -> CloudProvider {
        CloudProvider(self.0.provider)
    }

    async fn label(&self) -> &str {
        &self.0.label
    }

    async fn state(&self) -> AccountState {
        self.0.state
    }

    /// Why the account is `FAILING`.
    async fn fault(&self) -> Option<&str> {
        self.0.fault.as_deref()
    }

    async fn connected_at(&self) -> DateTime<Utc> {
        self.0.connected_at
    }

    /// The ISO code of the prices; empty until the hub read them, or when there are none.
    async fn currency(&self) -> &str {
        &self.0.currency
    }

    /// The most that a month of all servers together may cost, before tax; null for no limit.
    async fn monthly_limit(&self) -> Option<f64> {
        self.0.limits.monthly
    }

    /// The most servers at the same time; null for no limit.
    async fn most_servers(&self) -> Option<i32> {
        self.0.limits.servers
    }

    /// What a month of the servers that Anima made costs, before tax, at the prices of their
    /// orders. A deleted server counts until the end of its started hour. Disks, addresses and
    /// traffic that the provider bills apart are not in it.
    async fn monthly_cost(&self, ctx: &Context<'_>) -> Result<f64> {
        Ok(self.standing(ctx).await?.monthly)
    }

    /// The servers that Anima made whose price is not known. `monthlyCost` leaves them out.
    async fn unpriced_servers(&self, ctx: &Context<'_>) -> Result<i64> {
        Ok(self.standing(ctx).await?.unpriced)
    }
}

/// K1 `CloudServer`: a server that Anima made or a person imported.
pub struct CloudServer {
    pub(super) account: model::Account,
    pub(super) server: model::CloudServer,
}

#[Object]
impl CloudServer {
    async fn id(&self) -> ID {
        ID(self.server.id.to_string())
    }

    async fn account(&self) -> CloudAccount {
        CloudAccount(self.account.clone())
    }

    /// The name on the link and of a new device; at the provider too when Anima made it.
    async fn name(&self) -> &str {
        &self.server.name
    }

    /// The name at the provider.
    async fn provider_name(&self) -> &str {
        self.server.name_at_provider()
    }

    /// The ID at the provider; null while the provider did not answer the order.
    async fn provider_id(&self) -> Option<&str> {
        self.server.provider_id.as_deref()
    }

    /// Whether a person imported it. Only a signed-in person deletes such a server, and it does not
    /// count against the limits of the account.
    async fn imported(&self) -> bool {
        self.server.is_imported()
    }

    async fn location(&self) -> &str {
        &self.server.location
    }

    /// The type, or the size for a provider that is sized by hand.
    #[graphql(name = "type")]
    async fn server_type(&self) -> &str {
        &self.server.server_type
    }

    async fn state(&self) -> Stage {
        self.server.state
    }

    /// Why it is `FAILED`.
    async fn fault(&self) -> Option<&str> {
        self.server.fault.as_deref()
    }

    /// Whether `importCloudServer` gives a new install code for it: it is not a device, and Anima
    /// does not install it now.
    async fn takes_install(&self) -> bool {
        self.server.takes_install()
    }

    /// The device that it became.
    async fn device(&self, ctx: &Context<'_>) -> Result<Option<Device>> {
        let Some(id) = self.server.device_id else {
            return Ok(None);
        };
        schema_dependency::<DataLoader<DevicesById>>(ctx)?
            .load_one(id)
            .await
            .map_err(internal)
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.server.created_at
    }

    /// The price of a month at the order, before tax; null when the provider did not say it.
    async fn monthly(&self) -> Option<f64> {
        self.server.monthly
    }

    /// When the hub deletes it by itself; null for no time.
    async fn delete_at(&self) -> Option<DateTime<Utc>> {
        self.server.delete_at
    }

    /// The hub deletes it after this many idle minutes; null for never.
    async fn idle_minutes(&self) -> Option<i32> {
        self.server.idle_minutes
    }

    /// Why the hub could not delete it at its end. It tries again each 10 minutes.
    async fn end_fault(&self) -> Option<&str> {
        self.server.end_fault.as_deref()
    }
}

/// K1 `CloudAccountOptions`.
pub struct CloudAccountOptions(pub(super) Offer);

#[Object]
impl CloudAccountOptions {
    /// The ISO code of the prices; empty when the provider has none.
    async fn currency(&self) -> &str {
        &self.0.currency
    }

    async fn locations(&self) -> Vec<CloudChoice<'_>> {
        let locations = self.0.locations.iter();
        locations
            .map(|one| CloudChoice::of(&one.id, &one.name))
            .collect()
    }

    /// Empty for a provider that is sized by hand.
    async fn types(&self) -> Vec<CloudServerType<'_>> {
        self.0.types.iter().map(CloudServerType).collect()
    }

    async fn images(&self) -> Vec<CloudImage<'_>> {
        self.0.images.iter().map(CloudImage::of).collect()
    }

    async fn ssh_keys(&self) -> Vec<CloudChoice<'_>> {
        let keys = self.0.ssh_keys.iter();
        keys.map(|one| CloudChoice::of(&one.id, &one.name))
            .collect()
    }
}

/// An ID that `createCloudServer` takes, and its name.
#[derive(SimpleObject)]
pub struct CloudChoice<'a> {
    id: &'a str,
    name: &'a str,
}

impl<'a> CloudChoice<'a> {
    const fn of(id: &'a str, name: &'a str) -> Self {
        Self { id, name }
    }
}

#[derive(SimpleObject)]
pub struct CloudImage<'a> {
    id: &'a str,
    name: &'a str,
    /// The one location that has it; null for each location.
    location: Option<&'a str>,
}

impl<'a> CloudImage<'a> {
    fn of(image: &'a Image) -> Self {
        Self {
            id: &image.id,
            name: &image.name,
            location: image.location.as_deref(),
        }
    }
}

pub struct CloudServerType<'a>(&'a ServerType);

#[Object]
impl CloudServerType<'_> {
    async fn id(&self) -> &str {
        &self.0.id
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn cores(&self) -> u32 {
        self.0.cores
    }

    async fn memory_mb(&self) -> u32 {
        self.0.memory_mb
    }

    /// 0 when the disk is not a part of the type.
    async fn disk_gb(&self) -> u32 {
        self.0.disk_gb
    }

    /// One entry for each location that can make the type now.
    async fn prices(&self) -> Vec<CloudPrice<'_>> {
        self.0.prices.iter().map(CloudPrice::of).collect()
    }
}

/// Before tax. Null when the provider does not say the price.
#[derive(SimpleObject)]
pub struct CloudPrice<'a> {
    location: &'a str,
    hourly: Option<f64>,
    monthly: Option<f64>,
}

impl<'a> CloudPrice<'a> {
    fn of(price: &'a Price) -> Self {
        Self {
            location: &price.location,
            hourly: price.hourly,
            monthly: price.monthly,
        }
    }
}
