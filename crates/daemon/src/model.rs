//! The I/O edge of model work at the machine (`contracts/compute/model-work.md`); the pure
//! checks are in `daemon_core::model_work`.

pub(crate) mod address;
pub mod cycle;
pub mod drain;
pub mod fetch;
pub mod folders;
pub mod found;
pub mod install;
pub mod load;
pub mod machine_files;
#[cfg(all(
    target_os = "linux",
    target_arch = "x86_64",
    any(test, feature = "magnitude-pilot")
))]
pub mod magnitude;
pub mod modes;
pub mod pull;
pub mod reports;
pub mod ring;
pub mod server;
pub mod sockets;
pub mod state;
pub mod supervise;
pub mod tree;
pub mod unpack;
