//! Copies folders from a drive or an old server into one shared folder of Anima OS.
//!
//! It never changes and never deletes the source. A copy counts as done only after each file was
//! read back from the drive of this server.
#![cfg(target_os = "linux")]

pub mod address;
pub mod command;
pub mod drives;
pub mod engine;
mod error;
pub mod host;
pub mod path;
mod private;
pub mod request;
pub mod server;
pub mod work;

pub use error::{Error, Result, Wish};

/// The account that owns each file in a shared folder (`FILES_ID` in anima-os-folders).
pub const FILES_ID: u32 = 60600;
