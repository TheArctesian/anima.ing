//! The catalogue that ships with Anima (HOST-047, R-299, R-300, tasks H38 and H60), and the GPU
//! hardware profiles of Anima OS (AOS-051). No read reaches a machine. An install that no refusal stops queues a managed apply on the
//! machine (`graphql`), and the hub records the entry and the recipe of the install (`installed`,
//! the one table of the domain, K2 1180), to offer its updates (tasks H317 and H320).

mod environment;
mod form;
pub mod graphql;
mod install;
pub mod installed;
mod listing;
mod model;
pub(in crate::work) mod overrides;
mod parts;
mod profiles;
mod shown;
mod store;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

pub(crate) use self::environment::files_of;
pub(in crate::work) use self::environment::filled_environment;
pub use self::form::{Form, Reason as FormReason, Said, choose, usable};
pub use self::install::{Ask, Install, Refusal, install};
pub use self::installed::{Installed, record as record_install};
pub use self::model::{EntryKind, Listed, MarkKind};

/// The entries that passed the static test, in the order of their identifiers.
static LISTED: LazyLock<Vec<Listed>> = LazyLock::new(|| listing::listed(::catalogue::shipped()));

#[must_use]
pub fn entries() -> &'static [Listed] {
    &LISTED
}

#[must_use]
pub fn entry(id: &str) -> Option<&'static Listed> {
    entries().iter().find(|listed| listed.entry.id == id)
}
