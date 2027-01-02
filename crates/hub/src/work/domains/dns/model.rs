//! A connected account, its domains and records, and one change of a record.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::provider::Provider;
use crate::ids::{DnsAccountId, DnsChangeId, SourceSecretId};

#[derive(Clone, Debug)]
pub(super) struct Account {
    pub id: DnsAccountId,
    pub provider: Provider,
    pub label: String,
    pub secret: SourceSecretId,
    /// The last refusal of the token, and none while it works.
    pub fault: Option<String>,
    pub connected_at: DateTime<Utc>,
}

/// K1 `DnsDomainState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "DnsDomainState")]
pub enum DomainState {
    /// The provider answers for the domain.
    Active,
    /// The domain does not use the name servers of the provider yet.
    Pending,
    /// A person paused the domain at the provider.
    Paused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Domain {
    pub id: String,
    pub name: String,
    pub state: DomainState,
    /// The name of the account at the provider that holds the domain.
    pub owner: String,
}

/// What a record says. `ttl` is in seconds; none is the automatic value of the provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Content {
    pub kind: String,
    pub name: String,
    pub value: String,
    pub ttl: Option<i32>,
    pub proxied: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Record {
    pub id: String,
    pub content: Content,
    /// The note at the provider, where Anima writes the ID of its change.
    pub note: String,
}

/// K1 `DnsRecordKind`: the kinds that Anima writes. It reads each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "DnsRecordKind")]
pub enum RecordKind {
    A,
    Aaaa,
    Cname,
    Txt,
}

impl RecordKind {
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::Aaaa => "AAAA",
            Self::Cname => "CNAME",
            Self::Txt => "TXT",
        }
    }

    pub(super) fn from_key(key: &str) -> Option<Self> {
        [Self::A, Self::Aaaa, Self::Cname, Self::Txt]
            .into_iter()
            .find(|kind| kind.key() == key)
    }
}

/// K1 `DnsChangeAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum, sqlx::Type)]
#[graphql(name = "DnsChangeAction")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Action {
    Create,
    Replace,
    Remove,
}

/// K1 `DnsChangeState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum, sqlx::Type)]
#[graphql(name = "DnsChangeState")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum ChangeState {
    /// It waits for the approval of a person.
    Waiting,
    /// Nobody approved it in time.
    Expired,
    /// A person approved it and the hub writes it.
    Writing,
    Done,
    /// Nothing changed at the provider.
    Failed,
    /// The provider did not say whether the change arrived. The next read of the domain shows it.
    Unknown,
}

/// One exact change. A row never changes after the proposal but for its state and its result.
#[derive(Clone, Debug)]
pub(super) struct Change {
    pub id: DnsChangeId,
    pub account: DnsAccountId,
    pub domain: String,
    pub domain_name: String,
    pub action: Action,
    /// The record that is replaced or removed.
    pub record: Option<String>,
    pub before: Option<Content>,
    pub after: Option<Content>,
    /// The SHA-256 of the records of the name at the proposal.
    pub seen: String,
    /// The SHA-256 of all of the above, which the person approves.
    pub digest: String,
    pub state: ChangeState,
    pub fault: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    /// False for a proposal of an API key or a declared agent.
    pub by_person: bool,
}
