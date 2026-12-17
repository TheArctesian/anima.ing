//! Library (XP-13). A catalogue entry is one copy, with explicit bibliographic identities.
mod capture;
mod connections;
mod discovery;
mod films;
pub use connections::spawn;
pub mod graphql;
mod lookup;
mod model;
mod store;
mod trackers;
mod vision;
mod wiring;
pub use wiring::Reading;
