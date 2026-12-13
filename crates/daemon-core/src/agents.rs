//! The catalog of agent programs that the daemon can install on a machine, and the pure check of
//! a recipe (BOT-058 to BOT-078, R-781). Pure: no step runs here; the daemon runs the steps (`BI4`)
//! and the probe of BOT-022 checks the program after the install (BOT-070).
//!
//! A recipe also serves the runner of the hub (K12 Section 6, THR-290, BOT-031): a recipe that is
//! [`Recipe::verified`] holds the address, the version and the SHA-256 of its script, and the
//! environment that turns the self-update off, which the catalogue of the runner pins.

mod catalog;
pub mod packages;
mod check;
mod recipe;
#[cfg(test)]
mod tests;

pub use catalog::{CATALOG, CLAUDE_CODE, CODEX, offered};
pub use check::{Place, Refusal, check, check_catalog};
pub use recipe::{
    Checksum, Citation, Command, Fetch, Machines, Offer, Pin, Recipe, SelfUpdate, Shell, SignIn,
    Step, Terms, Vendor,
};
