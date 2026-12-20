//! The catalogue that ships with Anima (HOST-047, R-299, R-300, tasks H38 and H60), and the GPU
//! hardware profiles of Anima OS (AOS-051). No read reaches a machine. An install that no refusal stops queues a managed apply on the
//! machine (`graphql`).

mod environment;
mod form;
pub mod graphql;
mod install;
mod listing;
mod model;
pub(in crate::work) mod overrides;
mod parts;
mod platform;
mod profiles;
mod shown;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

use crate::{fleet::metrics, ids::DeviceId};

pub(crate) use self::environment::files_of;
pub(in crate::work) use self::environment::filled_environment;
pub use self::form::{Form, Reason as FormReason, Said, choose, usable};
pub use self::install::{Ask, Install, Refusal, install};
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

/// The processor fit of the GPU form of `backend` of `listed` (`compose.yaml` for `None`) on
/// `device`, from the processor that its daemon last sent (HOST-064, task H315). The install, the
/// Hosting request and its approval refuse what does not fit.
///
/// # Errors
/// The read of the inventory of the device fails.
pub(crate) async fn platform_on(
    conn: &mut sqlx::PgConnection,
    listed: &Listed,
    backend: Option<::catalogue::gpu::Backend>,
    device: DeviceId,
) -> Result<platform::Fit, metrics::Error> {
    let architecture = metrics::architecture_for(conn, device).await?;
    Ok(platform::fit(listed, backend, architecture))
}
