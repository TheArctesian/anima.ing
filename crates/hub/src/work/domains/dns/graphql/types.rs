//! What the API says about DNS providers, accounts, domains, records and changes.

use async_graphql::{ID, Object, SimpleObject};
use chrono::{DateTime, Utc};

use crate::work::domains::dns::{
    model::{self, Action, ChangeState, DomainState},
    provider::Provider,
};

/// K1 `DnsProvider`.
pub struct DnsProvider(pub(super) Provider);

#[Object]
impl DnsProvider {
    /// What `connectDnsAccount` takes.
    async fn key(&self) -> &str {
        self.0.key()
    }

    async fn name(&self) -> &str {
        self.0.name()
    }

    /// The page of the provider that makes a token, with the permissions filled in.
    async fn token_link(&self) -> &str {
        self.0.token_link()
    }
}

/// K1 `DnsAccount`.
pub struct DnsAccount(pub(super) model::Account);

#[Object]
impl DnsAccount {
    async fn id(&self) -> ID {
        ID(self.0.id.to_string())
    }

    async fn provider(&self) -> DnsProvider {
        DnsProvider(self.0.provider)
    }

    async fn label(&self) -> &str {
        &self.0.label
    }

    /// Why the provider refused the token at the last read of the domains; null while it works.
    async fn fault(&self) -> Option<&str> {
        self.0.fault.as_deref()
    }

    async fn connected_at(&self) -> DateTime<Utc> {
        self.0.connected_at
    }
}

/// K1 `DnsDomain`.
pub struct DnsDomain(pub(super) model::Domain);

#[Object]
impl DnsDomain {
    /// The identifier of the provider.
    async fn id(&self) -> ID {
        ID(self.0.id.clone())
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn state(&self) -> DomainState {
        self.0.state
    }

    /// The name of the account at the provider that holds the domain.
    async fn owner(&self) -> &str {
        &self.0.owner
    }
}

/// What a record says.
#[derive(SimpleObject)]
pub struct DnsRecordContent {
    /// For example `A`, `CNAME` or `MX`.
    kind: String,
    /// The full name.
    name: String,
    value: String,
    /// Seconds; null is the automatic time of the provider.
    ttl: Option<i32>,
    /// Whether the provider stands between the visitor and the address.
    proxied: bool,
}

impl From<model::Content> for DnsRecordContent {
    fn from(content: model::Content) -> Self {
        Self {
            kind: content.kind,
            name: content.name,
            value: content.value,
            ttl: content.ttl,
            proxied: content.proxied,
        }
    }
}

/// K1 `DnsRecord`.
#[derive(SimpleObject)]
pub struct DnsRecord {
    /// The identifier of the provider.
    id: ID,
    content: DnsRecordContent,
    /// Anima changes and removes only the records that it made.
    made_by_anima: bool,
}

impl DnsRecord {
    pub(super) fn of((record, made_by_anima): (model::Record, bool)) -> Self {
        Self {
            id: ID(record.id),
            content: record.content.into(),
            made_by_anima,
        }
    }
}

/// K1 `DnsChange`.
pub struct DnsChange(pub(super) model::Change);

#[Object]
impl DnsChange {
    async fn id(&self) -> ID {
        ID(self.0.id.to_string())
    }

    async fn account(&self) -> ID {
        ID(self.0.account.to_string())
    }

    /// The ID of the domain.
    async fn domain(&self) -> ID {
        ID(self.0.domain.clone())
    }

    async fn domain_name(&self) -> &str {
        &self.0.domain_name
    }

    async fn action(&self) -> Action {
        self.0.action
    }

    /// The record now; null for a new record.
    async fn before(&self) -> Option<DnsRecordContent> {
        self.0.before.clone().map(Into::into)
    }

    /// The record after the change; null for a removal.
    async fn after(&self) -> Option<DnsRecordContent> {
        self.0.after.clone().map(Into::into)
    }

    /// Names this exact change. `approveDnsChange` takes it.
    async fn digest(&self) -> &str {
        &self.0.digest
    }

    async fn state(&self) -> ChangeState {
        self.0.state
    }

    /// Why the change failed or is not known.
    async fn fault(&self) -> Option<&str> {
        self.0.fault.as_deref()
    }

    /// False when a program proposed it: an API key or a declared agent.
    async fn by_person(&self) -> bool {
        self.0.by_person
    }

    /// No approval is possible after this time.
    async fn expires_at(&self) -> DateTime<Utc> {
        self.0.expires_at
    }
}
