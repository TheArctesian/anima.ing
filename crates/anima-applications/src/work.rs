//! The check of each request (contract K10 Sections 6.4.1 to 6.4.3 and 6.4.6 to 6.4.11).

pub mod adopted;
pub mod apply;
pub mod back;
pub mod container;
pub mod prune;
pub mod removal;

pub mod catalogue_override;

use crate::{
    Inventory, PairFile, Paths, Records, Refusal, Settings,
    settings::{Machine, Managed},
};

/// What the program knows when it takes one item.
#[derive(Clone, Copy, Debug)]
pub struct Facts<'a> {
    pub settings: &'a Settings,
    /// The real paths that the program resolved at its start.
    pub paths: &'a Paths,
    /// What the engine has now.
    pub inventory: &'a Inventory,
    /// The applications that Anima installed, from the folders of the program.
    pub records: &'a Records,
    /// The file of the record of the first pair of a hub.
    pub pair: PairFile<'a>,
    pub machine: &'a Machine,
    /// True while the program runs a different item that changes Docker. The item that is
    /// checked does not count, also between its own parts.
    pub busy: bool,
}

pub(crate) fn managed<'a>(facts: &Facts<'a>) -> Result<&'a Managed, Refusal> {
    facts
        .settings
        .managed
        .as_ref()
        .ok_or(Refusal::ApplicationsOff)
}

pub(crate) const fn free(facts: &Facts<'_>) -> Result<(), Refusal> {
    if facts.busy {
        Err(Refusal::Busy)
    } else {
        Ok(())
    }
}
