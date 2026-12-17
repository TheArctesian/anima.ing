//! The macOS and Linux local model address.

pub mod agent;
pub mod chat;
mod command;
mod documents;
mod hub;
mod inventory;
mod listener;
mod peer;
mod policy;
mod protocol;
mod route;
mod upstream;
mod usage;

pub use command::AddressCommand;
