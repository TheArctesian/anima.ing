//! What an account may cost (CVM-031): a limit on the price of a month of its servers together,
//! and on their number. Only a person sets them. The provider is never asked to enforce them, so
//! a server that Anima did not make does not count.

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgConnection;

use super::{
    CloudServers, Error,
    accounts::{NO_ACCOUNT, entry},
    model::{Account, CloudServer},
    providers::{Offer, Order},
    store,
};
use crate::{
    fleet::{events::AuditAction, link::graphql::Record},
    ids::CloudAccountId,
};

const HOURS_IN_MONTH: f64 = 730.0;
const MOST_MONEY: f64 = 1_000_000.0;
/// Sums of prices are not exact in the last digits.
const HALF_A_CENT: f64 = 0.005;

const NO_PRICES: &str =
    "This provider gives no prices, so a monthly limit cannot be checked. Use a number of servers.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Limits {
    pub monthly: Option<f64>,
    pub servers: Option<i32>,
}

/// What the account has now.
#[derive(Clone, Copy, Debug, Default, PartialEq, sqlx::FromRow)]
pub(super) struct Standing {
    pub servers: i64,
    /// The month of the servers with a known price, and of those that are deleted and billed to
    /// the end of their hour.
    pub monthly: f64,
    /// The servers whose price the provider did not say.
    pub unpriced: i64,
}

/// The price of a month of `order`, or `None` when the provider does not say it.
fn month_of(offer: &Offer, order: &Order) -> Option<f64> {
    let kind = (offer.types.iter()).find(|one| one.id == order.server_type)?;
    let price = (kind.prices.iter()).find(|one| one.location == order.location)?;
    price
        .monthly
        .or_else(|| price.hourly.map(|hour| hour * HOURS_IN_MONTH))
}

/// Why the account may not have `count` more servers of `monthly` each, or `None` when it may.
pub(super) fn refusal(
    account: &Account,
    standing: Standing,
    (count, monthly): (usize, Option<f64>),
) -> Option<String> {
    let limits = account.limits;
    let more = i64::try_from(count).unwrap_or(i64::MAX);
    if let Some(most) = limits.servers
        && standing.servers.saturating_add(more) > i64::from(most)
    {
        return Some(format!(
            "The limit of this account is {most} servers, and it has {}. Delete one, or a person can change the limit.",
            standing.servers
        ));
    }
    let limit = limits.monthly?;
    let currency = &account.currency;
    let Some(monthly) = monthly else {
        return Some(format!(
            "This account has a limit of {limit:.2} {currency} a month, and the provider does not say the price of this server."
        ));
    };
    if standing.unpriced > 0 {
        return Some(format!(
            "This account has a limit of {limit:.2} {currency} a month, and the price of a server that it has is not known."
        ));
    }
    let asked = total(monthly, count);
    (standing.monthly + asked > limit + HALF_A_CENT).then(|| {
        let (what, smaller) = match count {
            1 => ("This server costs".to_owned(), "a smaller one"),
            _ => (format!("These {count} servers cost"), "fewer or smaller ones"),
        };
        format!(
            "{what} {asked:.2} {currency} a month. With the {:.2} that count now, it passes the limit of {limit:.2} {currency} a month. Delete a server, choose {smaller}, or a person can change the limit.",
            standing.monthly
        )
    })
}

/// The price of a month of `count` servers.
pub(super) fn total(monthly: f64, count: usize) -> f64 {
    monthly * f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

/// Whether two prices are the same money, or both are not known.
pub(super) fn same_money(one: Option<f64>, other: Option<f64>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => (one - other).abs() < HALF_A_CENT,
        (None, None) => true,
        _ => false,
    }
}

/// The end of the hour of `server` that is running at `now`: providers bill a started hour.
pub(super) fn billed_until(server: &CloudServer, now: DateTime<Utc>) -> DateTime<Utc> {
    let hours = (now - server.created_at).num_hours().max(0) + 1;
    server.created_at + TimeDelta::hours(hours)
}

fn checked(limits: Limits) -> Result<Limits, Error> {
    let money = |limit: f64| limit > 0.0 && limit <= MOST_MONEY;
    if limits.monthly.is_some_and(|limit| !money(limit)) {
        return Err(Error::Input {
            field: "monthly",
            message: "Give a limit above 0 and up to 1000000, or none.",
        });
    }
    if (limits.servers).is_some_and(|most| !(1..=1000).contains(&most)) {
        return Err(Error::Input {
            field: "servers",
            message: "Give 1 to 1000 servers, or none.",
        });
    }
    Ok(limits)
}

impl CloudServers {
    /// Replaces both limits. Servers that are there already stay, also above a new limit.
    pub(super) async fn limit(
        &self,
        id: CloudAccountId,
        limits: Limits,
        by: Record,
    ) -> Result<Account, Error> {
        let limits = checked(limits)?;
        let mut account = self.account(id).await?;
        if limits.monthly.is_some() && account.currency.is_empty() {
            account.currency = self.offer(&account).await?.currency;
            if account.currency.is_empty() {
                return Err(Error::Input {
                    field: "monthly",
                    message: NO_PRICES,
                });
            }
        }
        let mut tx = self.db.begin().await?;
        store::set_limits(&mut tx, id, limits).await?;
        account.limits = limits;
        let mut entry = entry(AuditAction::Update, &account, "Changed the limits of");
        entry.change = json!({
            "provider": account.provider.key(), "label": account.label,
            "monthly": limits.monthly, "currency": account.currency, "servers": limits.servers,
        });
        by.trail().write(&mut tx, entry).await?;
        tx.commit().await?;
        Ok(account)
    }

    /// The price of a month of `order`. An account with no monthly limit orders with no known
    /// price too. A price in a different currency than the one of the account is not known: it
    /// cannot be added to the others.
    pub(super) async fn month(
        &self,
        account: &Account,
        order: &Order,
    ) -> Result<Option<f64>, Error> {
        if account.provider.sized_by_hand() {
            return Ok(Some(0.0));
        }
        match self.offer(account).await {
            Ok(offer) => {
                let currency = self.account(account.id).await?.currency;
                Ok(month_of(&offer, order).filter(|_| offer.currency == currency))
            }
            Err(error) if account.limits.monthly.is_some() => Err(error),
            Err(_) => Ok(None),
        }
    }
}

/// Refuses `servers`, which cost the same each, when they pass a limit together. It locks the
/// account until the end of the transaction, so two orders at the same time cannot pass it.
pub(super) async fn admit(
    conn: &mut PgConnection,
    id: CloudAccountId,
    (servers, now): (&[CloudServer], DateTime<Utc>),
) -> Result<(), Error> {
    let account = store::locked_account(&mut *conn, id).await?;
    let account = account.ok_or(Error::NotFound(NO_ACCOUNT))?;
    let standing = store::standing(&mut *conn, id, now).await?;
    let monthly = servers.first().and_then(|server| server.monthly);
    match refusal(&account, standing, (servers.len(), monthly)) {
        Some(words) => Err(Error::Limit(words)),
        None => Ok(()),
    }
}
