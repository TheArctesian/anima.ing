//! The copy and its jobs on real folders. Drives, servers and units are stand-ins; the real ones
//! are in os/tests/nixos/bring-over-vm.nix.
#![cfg(target_os = "linux")]
mod agreed;
mod browsing;
mod damaged;
mod engine;
mod flow;
mod hostile;
mod killed;
mod placing;
mod secrets;
mod stopping;
mod whole;
mod world;
