//! The hub on this computer (one-click plan S4, S6): `anima-local-hub run` keeps the hub's group up.
//! Nothing here knows what the hub does, and the hub does not know that this program started it.

pub mod account;
pub mod busy;
mod child;
mod folders;
pub mod group;
mod link_member;
mod log_file;
mod members;
mod plain_file;
pub mod programs;
pub mod root_copy;
pub mod run;
pub mod state;
mod stop_marker;
pub mod units;
mod vault_key;

pub use child::{ChildError, Stop};
pub use folders::Folders;
pub use link_member::Backoff;
pub use members::{
    Carried, LinkPaths, Pool, RelayController, tell_the_daemon, this_computer_daemon,
};
pub use vault_key::KeyError;

#[cfg(all(test, windows))]
mod windows_tests;
