//! Servers that Anima makes in a person's own cloud accounts (CVM-030): the hub keeps the
//! credentials sealed, orders a server, follows it until it is a device, and deletes it. A person
//! can also import a server that the account has already (CVM-033), or order several servers at once (CVM-034).
//! What each provider does is in the crate `cloud-servers`.

mod accounts;
mod ending;
mod error;
mod first_boot;
pub mod graphql;
mod importing;
mod install_line;
mod limits;
mod making;
mod model;
mod outbound;
mod releases;
mod removing;
mod several;
mod store;
mod worker;

use std::{path::PathBuf, sync::Arc};

use sqlx::PgPool;

pub use cloud_servers as providers;
pub(crate) use ending::{Activity, Due, due};
pub use error::Error;
pub(crate) use model::CloudServer;
pub use outbound::Outbound;
pub use worker::spawn;

use crate::{
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::{Bus, ClientAddr, Operator},
        link::{
            ComputerClaims,
            graphql::{Desk, Record},
        },
    },
};
use providers::Caller;

/// What the domain works with. Each clone acts on the same accounts and the same link.
#[derive(Clone)]
pub struct CloudServers {
    pub db: PgPool,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
    pub vault: Vault,
    pub caller: Arc<dyn Caller>,
    /// The origin of the release host (ROL-006).
    pub releases: String,
    /// `ANIMA_LINK_CONTROL`; a new server joins through the link, so without one none is made.
    pub link_control: Option<PathBuf>,
    pub claims: ComputerClaims,
}

impl CloudServers {
    fn record(&self, who: (Operator, ClientAddr)) -> Record {
        Record {
            pool: self.db.clone(),
            bus: self.bus.clone(),
            who,
            now: self.clock.now(),
        }
    }

    fn desk(&self, who: (Operator, ClientAddr)) -> Result<Desk, Error> {
        let record = self.record(who);
        Desk::new(self.link_control.clone(), self.claims.clone(), record).map_err(Error::Link)
    }
}
