//! What several servers would be called and cost. Writes and orders nothing.

use std::collections::HashSet;

use uuid::Uuid;

use super::asked::{checked_count, names, plan_id};
use crate::fleet::{
    cloud_servers::{CloudServers, Error, limits, model::Account, providers::Order, store},
    link::graphql::Record,
};

/// What a person thinks of ordering.
pub(in crate::fleet::cloud_servers) struct Wanted {
    pub base: String,
    pub count: usize,
    /// An order with no name and no image.
    pub kind: Order,
}

pub(in crate::fleet::cloud_servers) struct Plan {
    /// The ID that the order gets.
    pub order: Uuid,
    pub account: Account,
    pub names: Vec<String>,
    /// The price of a month of each.
    pub each: Option<f64>,
    /// Why the hub refuses the order now.
    pub refusal: Option<String>,
}

impl Plan {
    /// The price of a month of all.
    pub fn monthly(&self) -> Option<f64> {
        self.each.map(|each| limits::total(each, self.names.len()))
    }
}

impl CloudServers {
    pub(in crate::fleet::cloud_servers) async fn plan(
        &self,
        account: &Account,
        wanted: Wanted,
        by: Record,
    ) -> Result<Plan, Error> {
        let count = checked_count(wanted.count, "count")?;
        let now = by.now;
        let desk = self.desk(by.who)?;
        let servers = self.opened(account).await?.servers().await;
        let at_provider = self.noted(account, servers).await?;
        let here = store::servers(&self.db).await?;
        let taken: HashSet<String> = (desk.names().await.map_err(Error::Link)?.into_iter())
            .chain(at_provider.into_iter().map(|server| server.name))
            .chain(here.into_iter().map(|server| server.name))
            .collect();
        let names = names(&wanted.base, count, &taken)?;
        let each = self.month(account, &wanted.kind).await?;
        // With the currency that the prices gave it.
        let account = self.account(account.id).await?;
        let standing = store::standing(&self.db, account.id, now).await?;
        let refusal = match limits::refusal(&account, standing, (count, each)) {
            Some(words) => Some(words),
            None => (self.check_pace(count, now).await.err()).map(|error| error.words()),
        };
        Ok(Plan {
            order: plan_id(now),
            account,
            names,
            each,
            refusal,
        })
    }
}
