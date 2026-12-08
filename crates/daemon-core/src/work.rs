//! The work route at the machine (`contracts/work-route.md`, K10): the pure decisions before, while
//! and after the daemon holds a job that the hub gave it. Nothing here asks the hub for work or starts
//! a program.

pub mod checks;
pub mod container;
pub mod holding;
pub mod native;
pub use crate::work_repositories as permitted;
pub mod record;
pub mod refusal;
mod shape;
pub mod socket;
pub mod steps;
#[cfg(test)]
mod tests;
pub mod types;
