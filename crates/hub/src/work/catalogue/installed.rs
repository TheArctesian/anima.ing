//! The catalogue entry of each installed application (HOST-065, HOST-066, HOST-068; tasks H317
//! and H320). The install records the entry, its version, its revision and the recipe that it
//! took; the hub compares that record with the catalogue that it ships, to offer an update, to
//! show a deprecation, and to say that an entry left the catalogue. Nothing here changes an
//! application: a person starts each update (HOST-021, ETH-004).

mod diff;
mod standing;
#[cfg(test)]
mod tests;

use catalogue::gpu::Backend;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub use self::diff::unified;
pub use self::standing::{Skipped, State, notes_between, offer};
use super::{Listed, store};
use crate::ids::DeviceId;

/// The recipe files that an install took: its Compose file and `environment.example`. Neither
/// holds a value of the environment file of the machine: the example has no value for a
/// generated variable (Section 13.6 of hosted-applications-stage-2.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub compose: String,
    pub example: String,
}

impl Recipe {
    /// The recipe of `listed` in the form of `backend`, `compose.yaml` for `None`.
    #[must_use]
    pub fn of(listed: &Listed, backend: Option<Backend>) -> Self {
        Self {
            compose: listed.compose_of(backend).to_owned(),
            example: listed.environment.clone(),
        }
    }
}

/// One application that the hub installed from the catalogue, as the install recorded it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub application: Uuid,
    pub device: DeviceId,
    /// The identifier of the entry.
    pub entry: String,
    pub name: String,
    pub version: String,
    /// The revision of the entry (HOST-065).
    pub revision: u32,
    /// The revision of the recipe files, as `CatalogueEntry.hostingRevision` gives it.
    pub recipe_revision: String,
    /// The GPU form that the install took; `None` for `compose.yaml` (task H281).
    pub backend: Option<Backend>,
    pub recipe: Recipe,
    pub installed_at: DateTime<Utc>,
}

impl Installed {
    /// The record of the install of `listed` in the form of `backend`, as the managed
    /// application `application` of `device`, at `now`.
    #[must_use]
    pub fn of(
        listed: &Listed,
        backend: Option<Backend>,
        (application, device): (Uuid, DeviceId),
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            application,
            device,
            entry: listed.entry.id.clone(),
            name: listed.entry.name.clone(),
            version: listed.entry.version.clone(),
            revision: listed.entry.anima.revision,
            recipe_revision: listed.revision.clone(),
            backend,
            recipe: Recipe::of(listed, backend),
            installed_at: now,
        }
    }

    /// The name of the Compose file of the install: `compose.yaml` or that of its GPU form.
    #[must_use]
    pub fn compose_file(&self) -> &'static str {
        self.backend.map_or("compose.yaml", Backend::file)
    }
}

/// Why the record of an install could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("catalogue store error")]
    Store(#[source] sqlx::Error),
}

/// Writes the record of an install in the caller's transaction, after the apply that binds the
/// application; the record goes with that binding.
///
/// # Errors
/// `Store` for a failed write; the caller rolls back.
pub async fn record(conn: &mut PgConnection, installed: &Installed) -> Result<(), Error> {
    store::insert(conn, installed).await.map_err(Error::Store)
}

/// The applications that the hub installed on `device` from the catalogue and that are still
/// bound to it.
///
/// # Errors
/// `Store` for a failed read.
pub async fn of_device(db: &PgPool, device: DeviceId) -> Result<Vec<Installed>, Error> {
    store::of_device(db, device).await.map_err(Error::Store)
}
