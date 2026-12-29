//! A connected account and a server that Anima made or a person imported in it.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, TimeDelta, Utc};

use super::{limits::Limits, providers::Provider};
use crate::ids::{CloudAccountId, CloudServerId, DeviceId, SourceSecretId};

/// K1 `CloudAccountState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum, sqlx::Type)]
#[graphql(name = "CloudAccountState")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum AccountState {
    Connected,
    /// The provider refused the credentials the last time that the hub used them.
    Failing,
}

/// K1 `CloudServerState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum, sqlx::Type)]
#[graphql(name = "CloudServerState")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Stage {
    /// The provider makes and starts it.
    Creating,
    /// It installs Anima and joins this hub.
    Joining,
    /// It is a device of this hub.
    Joined,
    /// It did not become a device. It can still exist at the provider, which then bills it.
    Failed,
}

#[derive(Clone, Debug)]
pub(super) struct Account {
    pub id: CloudAccountId,
    pub provider: Provider,
    pub label: String,
    pub state: AccountState,
    pub secret: SourceSecretId,
    pub fault: Option<String>,
    pub connected_at: DateTime<Utc>,
    /// The ISO code of the prices; empty until the hub read them, or when there are none.
    pub currency: String,
    pub limits: Limits,
}

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CloudServer {
    pub id: CloudServerId,
    pub account_id: CloudAccountId,
    pub provider_id: Option<String>,
    pub name: String,
    pub location: String,
    pub server_type: String,
    pub image: String,
    pub state: Stage,
    /// What the adapter needs to follow the creation; no secret.
    pub follow: String,
    pub fault: Option<String>,
    pub device_id: Option<DeviceId>,
    pub created_at: DateTime<Utc>,
    /// The price of a month at the order, before tax, when the provider said it.
    pub monthly: Option<f64>,
    pub delete_at: Option<DateTime<Utc>>,
    pub idle_minutes: Option<i32>,
    pub end_set_at: Option<DateTime<Utc>>,
    /// Why the last try to delete it by itself did not succeed.
    pub end_fault: Option<String>,
    pub end_tried_at: Option<DateTime<Utc>>,
    /// The name at the provider of a server that a person imported (CVM-033).
    pub imported_as: Option<String>,
    /// The SHA-256 of the claim in each of its install codes: the device that used one is this server.
    pub install_claims: Vec<Vec<u8>>,
    /// When it began to wait for a person to use a second install code.
    pub waits_since: Option<DateTime<Utc>>,
}

impl CloudServer {
    /// Whether a person imported it, so that Anima did not make it.
    pub const fn is_imported(&self) -> bool {
        self.imported_as.is_some()
    }

    /// Whether a person can get a new install code for it. A new code ends the one before, so a
    /// server that Anima installs takes none until that failed.
    pub(super) const fn takes_install(&self) -> bool {
        self.device_id.is_none()
            && self.provider_id.is_some()
            && match self.state {
                Stage::Creating => false,
                Stage::Joining => self.is_imported() || self.waits_since.is_some(),
                Stage::Joined | Stage::Failed => true,
            }
    }

    /// Whether it had its time to join.
    pub(super) fn is_late(&self, now: DateTime<Utc>) -> bool {
        now - self.waits_since.unwrap_or(self.created_at) > LONGEST_MAKING
    }

    pub(super) fn name_at_provider(&self) -> &str {
        self.imported_as.as_deref().unwrap_or(&self.name)
    }
}

/// How long after an order with no answer the provider can still list the server for the first
/// time. Proxmox names a clone only when its copy ends.
pub(super) const fn longest_unseen(provider: Provider) -> TimeDelta {
    if provider.installs_after_start() {
        LONGEST_MAKING
    } else {
        TimeDelta::minutes(5)
    }
}

/// The install downloads some 100 MB on a small server, and a clone copies a whole disk.
pub(super) const LONGEST_MAKING: TimeDelta = TimeDelta::minutes(30);

const LONGEST_NAME: usize = 63;

/// Small letters, digits and hyphens: a name that is a host name at each provider.
pub(super) fn is_name(name: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let bytes = name.as_bytes();
    (1..=LONGEST_NAME).contains(&bytes.len())
        && bytes.iter().all(|&byte| plain(byte) || byte == b'-')
        && bytes.first().copied().is_some_and(plain)
        && bytes.last().copied().is_some_and(plain)
}

/// A host name that is close to the name at the provider.
pub(super) fn suggested(name: &str) -> String {
    let plain: String = (name.to_ascii_lowercase().chars())
        .map(|one| {
            if one.is_ascii_alphanumeric() {
                one
            } else {
                '-'
            }
        })
        .collect();
    let parts: Vec<&str> = plain.split('-').filter(|part| !part.is_empty()).collect();
    let mut name = parts.join("-");
    name.truncate(LONGEST_NAME);
    let name = name.trim_end_matches('-');
    if name.is_empty() { "server" } else { name }.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cvm_033_a_suggested_name_is_a_host_name() {
        let long = format!("{}-{}", "a".repeat(62), "b");
        for (name, wanted) in [
            ("web-1", "web-1"),
            ("Web Server #1 (prod)", "web-server-1-prod"),
            ("db.example.com", "db-example-com"),
            ("Büro", "b-ro"),
            ("--", "server"),
            (long.as_str(), &"a".repeat(62)),
        ] {
            assert_eq!(suggested(name), wanted);
            assert!(is_name(&suggested(name)), "{name}");
        }
    }
}
