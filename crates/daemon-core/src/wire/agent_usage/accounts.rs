//! The `accounts` member of `agentUsage` and the hub's check of it (K8 Section 4; AIS-022,
//! THR-149).

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::agent_usage::account::{
    Account, Address, Limit, MAX_ACCOUNTS, MAX_LIMITS, ProfileHandle, is_key, is_plan, is_window,
};
use crate::agent_usage::{Source, is_word};

/// `source` is text, so an account of a source this hub does not know can be dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchAccount {
    pub source: String,
    pub key: String,
    /// A text that is not an email address makes the batch `MALFORMED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<Address>,
    /// The handle of the account profile (OD-E37); a text that is not a handle makes the batch
    /// `MALFORMED`. Sent only to a hub that answered `profileHandles` (K8 Section 8.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileHandle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    #[serde(default)]
    pub limits: Vec<BatchLimit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchLimit {
    pub window: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_percent: Option<u8>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "optional_time"
    )]
    pub resets_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub reached: bool,
}

/// The accounts of the known sources; `None` when the list breaks K8 Section 4.
#[must_use]
pub fn accepted(accounts: Vec<BatchAccount>) -> Option<Vec<Account>> {
    // One entry for each source and key: one for each profile (R-784).
    let named: BTreeSet<(&str, &str)> = accounts
        .iter()
        .map(|one| (one.source.as_str(), one.key.as_str()))
        .collect();
    let fits = accounts.len() <= MAX_ACCOUNTS
        && named.len() == accounts.len()
        && accounts.iter().all(BatchAccount::fits);
    fits.then(|| {
        accounts
            .into_iter()
            .filter_map(BatchAccount::known)
            .collect()
    })
}

impl BatchAccount {
    #[must_use]
    pub fn fits(&self) -> bool {
        let windows: BTreeSet<&str> = self.limits.iter().map(|one| one.window.as_str()).collect();
        is_word(&self.source)
            && is_key(&self.key)
            && self.plan.as_deref().is_none_or(is_plan)
            && self.limits.len() <= MAX_LIMITS
            && windows.len() == self.limits.len()
            && self.limits.iter().all(|one| {
                is_window(&one.window) && one.used_percent.is_none_or(|used| used <= 100)
            })
    }

    fn known(self) -> Option<Account> {
        Some(Account {
            source: Source::parse(&self.source)?,
            key: self.key,
            address: self.address,
            profile: self.profile,
            plan: self.plan,
            limits: self
                .limits
                .into_iter()
                .map(|one| Limit {
                    window: one.window,
                    used_percent: one.used_percent,
                    resets_at: one.resets_at,
                    reached: one.reached,
                })
                .collect(),
        })
    }
}

impl From<&Account> for BatchAccount {
    fn from(account: &Account) -> Self {
        Self {
            source: account.source.as_str().to_owned(),
            key: account.key.clone(),
            address: account.address.clone(),
            profile: account.profile.clone(),
            plan: account.plan.clone(),
            limits: account
                .limits
                .iter()
                .map(|one| BatchLimit {
                    window: one.window.clone(),
                    used_percent: one.used_percent,
                    resets_at: one.resets_at,
                    reached: one.reached,
                })
                .collect(),
        }
    }
}

/// An optional K8 time (Section 1).
mod optional_time {
    use chrono::{DateTime, Utc};
    use serde::{Deserialize, Deserializer, Serializer};

    #[expect(
        clippy::ref_option,
        reason = "serde's `with` passes the field by reference"
    )]
    pub fn serialize<S: Serializer>(
        time: &Option<DateTime<Utc>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match time {
            Some(time) => crate::wire::times::serialize(time, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<DateTime<Utc>>, D::Error> {
        #[derive(Deserialize)]
        struct Time(#[serde(with = "crate::wire::times")] DateTime<Utc>);
        Ok(Option::<Time>::deserialize(deserializer)?.map(|Time(time)| time))
    }
}
