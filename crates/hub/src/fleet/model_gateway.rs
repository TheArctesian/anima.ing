//! Cloud models for the programs of the operator: the upstreams and the path to each one
//! (MGW-001 to MGW-023). A model of the operator never passes here (R-131, R-705).

pub mod connection;
pub mod graphql;
mod guard;
mod key;
mod meter;
pub mod provider;
pub mod reading;
mod receipt;
mod refusal;
mod relay;
mod request;
mod room;
pub mod routes;
mod store;
pub mod upstream;

use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    clock::Clock,
    fleet::{
        cloud_servers::providers::Caller,
        credentials::{Secret, Vault},
        events::{Bus, ClientAddr, Operator, Trail},
    },
};
use connection::{Connecting, Connection, Error};
use reading::Fault;

/// Who asked, and from where.
type Who = (Operator, ClientAddr);

/// What the domain works with. Each clone acts on the same upstreams.
#[derive(Clone)]
pub struct ModelGateway {
    pub db: PgPool,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
    pub vault: Vault,
    pub caller: Arc<dyn Caller>,
}

impl ModelGateway {
    fn trail(&self, who: &Who) -> Trail<'_> {
        Trail::new(&self.bus, who.clone(), self.clock.now())
    }

    /// Asks the provider for its models with the key, then stores the key sealed. A provider
    /// with no list is connected without that check.
    async fn connect(&self, asked: Connecting<'_>, who: &Who) -> Result<Connection, Error> {
        connection::check(&asked)?;
        let key = Secret::new(asked.key.trim().as_bytes().to_vec());
        match reading::models(&*self.caller, &asked.upstream, &key).await {
            Ok(_) | Err(Fault::NoList) => {}
            Err(fault) => return Err(fault.into()),
        }
        let trail = self.trail(who);
        let now = trail.now;
        let mut tx = self.db.begin().await?;
        let made = connection::connect(&mut tx, &self.vault, asked, (trail, now)).await?;
        tx.commit().await?;
        Ok(made)
    }

    async fn disconnect(&self, name: &str, who: &Who) -> Result<(), Error> {
        let mut tx = self.db.begin().await?;
        connection::disconnect(&mut tx, name, self.trail(who)).await?;
        Ok(tx.commit().await?)
    }

    async fn offer(
        &self,
        (name, models): (&str, Vec<String>),
        who: &Who,
    ) -> Result<Connection, Error> {
        let mut tx = self.db.begin().await?;
        let offered = connection::offer(&mut tx, (name, models), self.trail(who)).await?;
        tx.commit().await?;
        Ok(offered)
    }

    /// The models that the provider has now for the stored key.
    async fn models(&self, name: &str) -> Result<Vec<String>, Error> {
        let connection = connection::named(&self.db, name).await?;
        let key = connection::key(&self.db, &self.vault, &connection).await?;
        Ok(reading::models(&*self.caller, &connection.upstream, &key).await?)
    }
}
