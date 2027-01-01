//! An order of several servers, written down as a whole before the first one is sent.

use chrono::TimeDelta;
use sqlx::types::Json;
use uuid::Uuid;

use super::{Asked, asked::is_fresh};
use crate::{
    fleet::{
        cloud_servers::{
            CloudServers, Error, limits,
            making::{kept, planned},
            model::{Account, CloudServer},
            store::{
                self,
                orders::{LineRow, OrderRow},
            },
        },
        link::graphql::Record,
    },
    ids::CloudServerId,
};

/// How long the hub keeps an order after it.
const KEPT: TimeDelta = TimeDelta::days(30);

const DIFFERENT: &str = "This order was sent before with other servers. Make a new plan.";
const OLD: &str = "This plan is older than one hour. Make a new one and look at its price.";
const PRICE: &str = "The price is not the one that was confirmed. Make a new plan and look at it.";
const NO_ORDER: &str = "Anima has no order with that ID.";
const TWICE: &str = "These servers are being ordered again already.";

/// What a person confirmed.
pub(in crate::fleet::cloud_servers) struct Confirmed {
    pub id: Uuid,
    pub asked: Asked,
    /// The price of a month of all servers; `None` when the plan had none.
    pub monthly: Option<f64>,
}

/// An order and what became of its servers.
pub(in crate::fleet::cloud_servers) struct Ordered {
    pub id: Uuid,
    pub account: Account,
    pub monthly: Option<f64>,
    pub lines: Vec<Line>,
}

pub(in crate::fleet::cloud_servers) struct Line {
    pub name: String,
    pub state: LineState,
    /// `None` when it was not made, or was deleted after that.
    pub server: Option<CloudServer>,
    pub fault: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::cloud_servers) enum LineState {
    Waiting,
    Ordered,
    Refused,
}

impl LineState {
    const fn of(line: &LineRow) -> Self {
        match (line.server_id, line.sent_at) {
            (None, _) => Self::Refused,
            (Some(_), None) => Self::Waiting,
            (Some(_), Some(_)) => Self::Ordered,
        }
    }
}

impl CloudServers {
    /// Writes the whole order down, or nothing. The worker sends it. An ID that the hub knows gives
    /// the order that is there, so a person who lost the answer asks again and pays once.
    pub(in crate::fleet::cloud_servers) async fn order_several(
        &self,
        account: &Account,
        confirmed: Confirmed,
        by: Record,
    ) -> Result<Ordered, Error> {
        let order = OrderRow {
            id: confirmed.id,
            account_id: account.id,
            asked: Json(confirmed.asked),
            monthly: confirmed.monthly,
            created_at: by.now,
        };
        if let Some(known) = store::orders::order(&self.db, order.id).await? {
            return self.repeated(&known, &order).await;
        }
        if !is_fresh(order.id, by.now) {
            return Err(Error::Conflict(OLD));
        }
        let servers = self
            .checked(account, (&order, &order.asked.names), &by)
            .await?;
        let mut tx = self.db.begin().await?;
        limits::admit(&mut tx, account.id, (&servers, by.now)).await?;
        if !store::orders::add(&mut tx, &order, by.now - KEPT).await? {
            tx.rollback().await?;
            let known = store::orders::order(&self.db, order.id).await?;
            return self
                .repeated(&known.ok_or(Error::NotFound(NO_ORDER))?, &order)
                .await;
        }
        for server in &servers {
            kept(&mut tx, account, (server, &by)).await?;
            store::orders::set_server(&mut tx, (order.id, &server.name), server.id).await?;
        }
        tx.commit().await?;
        self.ordered(order).await
    }

    /// Orders the refused servers of an order again, at the price that was confirmed.
    pub(in crate::fleet::cloud_servers) async fn order_again(
        &self,
        id: Uuid,
        by: Record,
    ) -> Result<Ordered, Error> {
        let order = self.order_row(id).await?;
        let refused: Vec<String> = (store::orders::lines(&self.db, id).await?.into_iter())
            .filter(|line| LineState::of(line) == LineState::Refused)
            .map(|line| line.name)
            .collect();
        if refused.is_empty() {
            return self.ordered(order).await;
        }
        let account = self.account(order.account_id).await?;
        let servers = self.checked(&account, (&order, &refused), &by).await?;
        let mut tx = self.db.begin().await?;
        limits::admit(&mut tx, account.id, (&servers, by.now)).await?;
        for server in &servers {
            kept(&mut tx, &account, (server, &by)).await?;
            let line = (order.id, server.name.as_str());
            if !store::orders::set_server(&mut tx, line, server.id).await? {
                return Err(Error::Conflict(TWICE));
            }
        }
        tx.commit().await?;
        self.ordered(order).await
    }

    pub(in crate::fleet::cloud_servers) async fn several(
        &self,
        id: Uuid,
    ) -> Result<Ordered, Error> {
        let order = self.order_row(id).await?;
        self.ordered(order).await
    }

    async fn order_row(&self, id: Uuid) -> Result<OrderRow, Error> {
        (store::orders::order(&self.db, id).await?).ok_or(Error::NotFound(NO_ORDER))
    }

    /// The servers `names` of the order as they are written down, when they can be made at the
    /// price that was confirmed.
    async fn checked(
        &self,
        account: &Account,
        (order, names): (&OrderRow, &[String]),
        by: &Record,
    ) -> Result<Vec<CloudServer>, Error> {
        let asked = &order.asked;
        self.check_pace(names.len(), by.now).await?;
        let desk = self.desk(by.who.clone())?;
        self.check_free(account, &desk, names).await?;
        let each = self.month(account, &asked.order("")).await?;
        let all = each.map(|each| limits::total(each, asked.names.len()));
        if !limits::same_money(all, order.monthly) {
            return Err(Error::Conflict(PRICE));
        }
        let planned =
            |name: &String| planned(account, &asked.order(name), (each, asked.ending()), by);
        Ok(names.iter().map(planned).collect())
    }

    async fn repeated(&self, known: &OrderRow, order: &OrderRow) -> Result<Ordered, Error> {
        let same = known.account_id == order.account_id
            && known.asked.0 == order.asked.0
            && limits::same_money(known.monthly, order.monthly);
        if same {
            self.several(known.id).await
        } else {
            Err(Error::Conflict(DIFFERENT))
        }
    }

    async fn ordered(&self, order: OrderRow) -> Result<Ordered, Error> {
        let mut lines = Vec::new();
        for line in store::orders::lines(&self.db, order.id).await? {
            let state = LineState::of(&line);
            let server = self.server_of(line.server_id).await?;
            lines.push(Line {
                name: line.name,
                state,
                server,
                fault: line.fault,
            });
        }
        Ok(Ordered {
            id: order.id,
            account: self.account(order.account_id).await?,
            monthly: order.monthly,
            lines,
        })
    }

    async fn server_of(&self, id: Option<CloudServerId>) -> Result<Option<CloudServer>, Error> {
        match id {
            Some(id) => Ok(store::server(&self.db, id).await?),
            None => Ok(None),
        }
    }
}
