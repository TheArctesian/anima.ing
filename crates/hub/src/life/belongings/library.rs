//! Library (XP-13). A catalogue entry is one copy, with explicit bibliographic identities.
mod capture;
pub mod graphql;
mod lookup;
mod model;
mod store;
mod trackers;
mod vision;
mod wiring;
pub use wiring::Reading;
