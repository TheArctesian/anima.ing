//! The checks that an Anima OS device makes of itself, "Check this machine" (AOS-048): the newest
//! report of each device, as identifiers, states and a time (K8 Section 4 `machineCheck`,
//! R-NEW-machinecheck). The words that a person reads are made here from the identifier.

pub mod graphql;
mod model;
mod store;

pub use model::DeviceMachineCheck;
pub use store::{forget, record};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("a kept machine check cannot be read")]
    Stored(#[from] serde_json::Error),
}
