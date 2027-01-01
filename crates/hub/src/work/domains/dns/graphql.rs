//! The DNS accounts GraphQL part (K1; HOST-076). To connect an account takes its token and to
//! approve a change is a decision, so only a signed-in person does them; the reads and the
//! proposals are open to a key with `DNS` as well. No answer holds a token (LOG-007, MCP-004).

mod types;

use async_graphql::{Context, ID, InputObject, Object, Result};
use zeroize::Zeroizing;

use super::{
    DnsAccounts, Error, Who,
    accounts::Connecting,
    changing::{Asked, NewValue},
    model::{Action, RecordKind},
    proposal::Wanted,
    provider::Provider,
    store,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, Identity, NewCode, ask_new_code, operator_only},
        events::{ActorKind, ClientAddr, Operator},
    },
    ids::{DnsAccountId, DnsChangeId},
};
pub use types::{DnsAccount, DnsChange, DnsDomain, DnsProvider, DnsRecord};

fn who(ctx: &Context<'_>) -> Result<Who> {
    Ok((
        schema_dependency::<Operator>(ctx)?.clone(),
        *schema_dependency::<ClientAddr>(ctx)?,
    ))
}

/// The signed-in person who decides `root`: never an API key and never a declared agent.
fn person(ctx: &Context<'_>, root: &'static str) -> Result<Who> {
    operator_only(ctx, root)?;
    let who = who(ctx)?;
    if who.0.actor.kind() == ActorKind::User {
        return Ok(who);
    }
    Err(coded(
        "Only a person decides about a DNS account and its changes.",
        ErrorCode::Forbidden,
    ))
}

/// Whether a person asks, and not an API key or a declared agent. A key made for a person also
/// acts as a user.
fn by_person(ctx: &Context<'_>) -> Result<bool> {
    Ok(
        schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::User
            && schema_dependency::<Identity>(ctx)?.api_key().is_none(),
    )
}

/// The accounts, with a limit on the requests to the provider when a program asks.
fn asked_by(ctx: &Context<'_>) -> Result<DnsAccounts> {
    let dns = schema_dependency::<DnsAccounts>(ctx)?;
    Ok(if by_person(ctx)? {
        dns.clone()
    } else {
        dns.for_a_program()
    })
}

/// A program on the computer of the person can use the sign-in of the app or of the command, so
/// there the second factor says that it is the person. A browser session needs no code.
async fn is_there(ctx: &Context<'_>, code: Option<&str>) -> Result<()> {
    if schema_dependency::<Identity>(ctx)?.is_person_in_browser() {
        return Ok(());
    }
    match ask_new_code(ctx, code).await? {
        NewCode::Passed => Ok(()),
        NewCode::Required => Err(invalid(&[FieldError::new(
            "totpCode",
            "Give a new code of your authenticator app.",
        )])),
        NewCode::NotEnrolled => Err(coded(
            "Approve the change in a browser, or add a second factor to this hub: anima-hub operator totp.",
            ErrorCode::Conflict,
        )),
        NewCode::SignedOut => Err(coded(
            "Five wrong codes signed you out. Sign in again.",
            ErrorCode::Unauthenticated,
        )),
        NewCode::Closed => Err(coded(
            "Five wrong codes were given. Approve the change in a browser, or try again in an hour.",
            ErrorCode::Conflict,
        )),
    }
}

#[derive(InputObject)]
pub struct ConnectDnsAccountInput {
    /// The `key` of a `DnsProvider`.
    provider: String,
    /// Empty for the name that the provider gives the account.
    #[graphql(default)]
    label: String,
    #[graphql(secret)]
    token: String,
    /// An account that gets this token in place of its own.
    replaces: Option<ID>,
}

#[derive(InputObject)]
pub struct DnsChangeInput {
    account: ID,
    /// The ID of a `DnsDomain`.
    domain: ID,
    action: Action,
    /// The record to replace or remove. Anima must have made it.
    record: Option<ID>,
    /// Only for a new record.
    kind: Option<RecordKind>,
    /// The full name of a new record, for example `photos.example.com`.
    name: Option<String>,
    /// The value of a new or replaced record.
    value: Option<String>,
    /// 60 to 86400 seconds; leave it out for the automatic time.
    ttl: Option<i32>,
    /// Whether the provider stands between the visitor and the address.
    #[graphql(default)]
    proxied: bool,
}

#[derive(InputObject)]
pub struct ApproveDnsChangeInput {
    /// The ID of a `DnsChange`.
    id: ID,
    /// The digest of the change that the person saw.
    digest: String,
    /// A new code of the authenticator app, when the hub asks for it.
    #[graphql(secret)]
    totp_code: Option<String>,
}

impl DnsChangeInput {
    fn asked(self) -> std::result::Result<Asked, Error> {
        let needs = |field, message| Error::Input { field, message };
        let record = (self.record).ok_or_else(|| needs("record", "Give the ID of the record."));
        let value = (self.value).ok_or_else(|| needs("value", "Give the value of the record."));
        Ok(match self.action {
            Action::Create => Asked::Create(Wanted {
                kind: (self.kind).ok_or_else(|| needs("kind", "Give the kind of the record."))?,
                name: (self.name).ok_or_else(|| needs("name", "Give the name of the record."))?,
                value: value?,
                ttl: self.ttl,
                proxied: self.proxied,
            }),
            Action::Replace => {
                let new = NewValue {
                    value: value?,
                    ttl: self.ttl,
                    proxied: self.proxied,
                };
                Asked::Replace(record?.0, new)
            }
            Action::Remove => Asked::Remove(record?.0),
        })
    }
}

fn account_id(id: &ID) -> std::result::Result<DnsAccountId, Error> {
    (id.parse()).map_err(|_| Error::NotFound("That DNS account is not connected to this hub."))
}

fn change_id(id: &ID) -> std::result::Result<DnsChangeId, Error> {
    (id.parse()).map_err(|_| Error::NotFound("There is no DNS change with that ID."))
}

#[derive(Default)]
pub struct Query;

#[Object(name = "DnsAccountsQuery")]
impl Query {
    /// The DNS providers that an account can be connected at.
    #[graphql(guard = "Authenticated")]
    async fn dns_providers(&self) -> Vec<DnsProvider> {
        Provider::ALL.into_iter().map(DnsProvider).collect()
    }

    /// The connected DNS accounts, by label.
    #[graphql(guard = "Authenticated")]
    async fn dns_accounts(&self, ctx: &Context<'_>) -> Result<Vec<DnsAccount>> {
        let accounts = store::accounts(pool(ctx)?).await.map_err(internal)?;
        Ok(accounts.into_iter().map(DnsAccount).collect())
    }

    /// Each domain that the account reaches now, by name. The hub asks the provider.
    #[graphql(guard = "Authenticated")]
    async fn dns_domains(&self, ctx: &Context<'_>, account: ID) -> Result<Vec<DnsDomain>> {
        let dns = asked_by(ctx)?;
        let domains = async {
            let account = dns.account(account_id(&account)?).await?;
            dns.domains(&account).await
        };
        let domains = domains.await.map_err(Error::into_graphql)?;
        Ok(domains.into_iter().map(DnsDomain).collect())
    }

    /// Each record of a domain now, with whether Anima made it. The hub asks the provider.
    #[graphql(guard = "Authenticated")]
    async fn dns_records(
        &self,
        ctx: &Context<'_>,
        account: ID,
        domain: ID,
    ) -> Result<Vec<DnsRecord>> {
        let dns = asked_by(ctx)?;
        let records = async {
            let account = dns.account(account_id(&account)?).await?;
            dns.records(&account, &domain).await
        };
        let records = records.await.map_err(Error::into_graphql)?;
        Ok(records.into_iter().map(DnsRecord::of).collect())
    }

    /// The changes that wait for the approval of a person, the first proposal first.
    #[graphql(guard = "Authenticated")]
    async fn dns_changes(&self, ctx: &Context<'_>) -> Result<Vec<DnsChange>> {
        let dns = schema_dependency::<DnsAccounts>(ctx)?;
        let changes = dns.to_approve().await.map_err(Error::into_graphql)?;
        Ok(changes.into_iter().map(DnsChange).collect())
    }

    /// One proposed change with its state.
    #[graphql(guard = "Authenticated")]
    async fn dns_change(&self, ctx: &Context<'_>, id: ID) -> Result<DnsChange> {
        let dns = asked_by(ctx)?;
        let change = async { dns.change(change_id(&id)?).await };
        change.await.map(DnsChange).map_err(Error::into_graphql)
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "DnsAccountsMutation")]
impl Mutation {
    /// Lists the domains with the token and keeps it sealed in this hub. For a signed-in person,
    /// never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn connect_dns_account(
        &self,
        ctx: &Context<'_>,
        input: ConnectDnsAccountInput,
    ) -> Result<DnsAccount> {
        let who = person(ctx, "connectDnsAccount")?;
        let dns = schema_dependency::<DnsAccounts>(ctx)?;
        let token = Zeroizing::new(input.token);
        let connected = async {
            let provider = Provider::from_key(&input.provider).ok_or(Error::Input {
                field: "provider",
                message: "Use the key of one of dnsProviders.",
            })?;
            let asked = Connecting {
                provider,
                label: input.label,
                token,
                replaces: input.replaces.as_ref().map(account_id).transpose()?,
            };
            dns.connect(asked, &who).await
        };
        (connected.await)
            .map(DnsAccount)
            .map_err(Error::into_graphql)
    }

    /// Forgets the account and its token. The records stay at the provider. For a signed-in
    /// person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn disconnect_dns_account(&self, ctx: &Context<'_>, id: ID) -> Result<ID> {
        let who = person(ctx, "disconnectDnsAccount")?;
        let dns = schema_dependency::<DnsAccounts>(ctx)?;
        let gone = async { dns.disconnect(account_id(&id)?, &who).await };
        gone.await.map(|()| id).map_err(Error::into_graphql)
    }

    /// Proposes one exact change of a record. Nothing changes at the provider before a person
    /// approves it with `approveDnsChange`, in 30 minutes.
    #[graphql(guard = "Authenticated")]
    async fn prepare_dns_change(
        &self,
        ctx: &Context<'_>,
        input: DnsChangeInput,
    ) -> Result<DnsChange> {
        let dns = asked_by(ctx)?;
        let by_person = by_person(ctx)?;
        let change = async {
            let account = account_id(&input.account)?;
            let domain = input.domain.to_string();
            dns.propose((account, &domain), input.asked()?, by_person)
                .await
        };
        change.await.map(DnsChange).map_err(Error::into_graphql)
    }

    /// Writes the change with this ID and digest, one time, when the records of the name are
    /// still those of the proposal. For a signed-in person, never an API key or an agent. The
    /// app and the command give a new `totpCode` each time; a browser session needs none.
    #[graphql(guard = "Authenticated")]
    async fn approve_dns_change(
        &self,
        ctx: &Context<'_>,
        input: ApproveDnsChangeInput,
    ) -> Result<DnsChange> {
        let who = person(ctx, "approveDnsChange")?;
        let dns = schema_dependency::<DnsAccounts>(ctx)?;
        let id = change_id(&input.id).map_err(Error::into_graphql)?;
        (dns.waits(id, &input.digest).await).map_err(Error::into_graphql)?;
        is_there(ctx, input.totp_code.as_deref()).await?;
        let change = dns.approve((id, input.digest), who).await;
        change.map(DnsChange).map_err(Error::into_graphql)
    }
}
