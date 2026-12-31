//! The accounts of the person at DNS providers (HOST-076, tasks H354 and H357): their domains and
//! records, and the exact changes that a person approved. The hub keeps the token sealed; it is in
//! no answer, no error and no log (LOG-007).

mod accounts;
mod changing;
mod cloudflare;
mod error;
pub mod graphql;
mod model;
mod pace;
mod proposal;
mod provider;
mod store;

use std::{
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, PoisonError},
};

use sqlx::PgPool;
use tokio::sync::Mutex;

use crate::{
    clock::Clock,
    fleet::{
        cloud_servers::providers::Caller,
        credentials::Vault,
        events::{Bus, ClientAddr, Operator, Trail},
    },
};
use error::Error;
use pace::Pace;

/// Who asked, and from where.
type Who = (Operator, ClientAddr);

/// The hub itself, when it finds the result of a write that a person approved.
fn hub_itself() -> Who {
    (Operator::hub(), ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST)))
}

/// What the domain works with. Each clone acts on the same accounts and takes the same turns.
#[derive(Clone)]
pub struct DnsAccounts {
    db: PgPool,
    bus: Bus,
    clock: Arc<dyn Clock>,
    vault: Vault,
    caller: Arc<dyn Caller>,
    /// One write at a time, so that nothing of this hub comes between the last look at a name and
    /// the write.
    turn: Arc<Mutex<()>>,
    programs: Arc<std::sync::Mutex<Pace>>,
}

impl DnsAccounts {
    #[must_use]
    pub fn new(
        (db, bus): (PgPool, Bus),
        clock: Arc<dyn Clock>,
        vault: Vault,
        caller: Arc<dyn Caller>,
    ) -> Self {
        Self {
            db,
            bus,
            clock,
            vault,
            caller,
            turn: Arc::default(),
            programs: Arc::default(),
        }
    }

    /// Refuses a program that makes the hub ask the provider too often.
    fn paced(&self, by_person: bool) -> Result<(), Error> {
        let mut programs = (self.programs.lock()).unwrap_or_else(PoisonError::into_inner);
        if by_person || programs.takes(self.clock.now()) {
            Ok(())
        } else {
            Err(Error::Paced)
        }
    }

    fn trail(&self, who: &Who) -> Trail<'_> {
        Trail::new(&self.bus, who.clone(), self.clock.now())
    }
}
