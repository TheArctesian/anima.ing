//! The macOS and Linux local model address.

pub mod agent;
pub mod chat;
mod cloud;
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

pub(crate) use documents::{ModelAddressModels, model_address_models};

pub use command::{AddressCommand, speech_folder};
pub use inventory::speech::NotReady;
pub use upstream::speech::{HearError, hear, ready as speech_ready};
