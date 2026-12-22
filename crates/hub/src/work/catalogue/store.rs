//! The only SQL of the schema `catalogue` (K2 1180, CQ-032): the catalogue entry of each
//! installed application (HOST-065, HOST-066, HOST-068).

use catalogue::gpu::Backend;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::installed::{Installed, Recipe};
use crate::ids::DeviceId;

type Row = (
    Uuid,
    DeviceId,
    String,
    String,
    String,
    i32,
    String,
    Option<String>,
    String,
    String,
    DateTime<Utc>,
);

fn installed_of(row: Row) -> Option<Installed> {
    let (application, device, entry, name, version, revision, recipe_revision, backend) =
        (row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7);
    let (compose, example, installed_at) = (row.8, row.9, row.10);
    let backend = match backend.as_deref() {
        None => None,
        Some(name) => Some(Backend::ALL.into_iter().find(|own| own.name() == name)?),
    };
    Some(Installed {
        application,
        device,
        entry,
        name,
        version,
        revision: u32::try_from(revision).ok()?,
        recipe_revision,
        backend,
        recipe: Recipe { compose, example },
        installed_at,
    })
}

/// Writes the record of an install in the caller's transaction, after the binding of the
/// application.
pub(super) async fn insert(conn: &mut PgConnection, installed: &Installed) -> sqlx::Result<()> {
    let revision =
        i32::try_from(installed.revision).map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
    sqlx::query(
        "insert into catalogue.installs (application_id, device_id, entry_id, name, version, \
         revision, recipe_revision, backend, compose, environment_example, installed_at) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(installed.application)
    .bind(installed.device)
    .bind(&installed.entry)
    .bind(&installed.name)
    .bind(&installed.version)
    .bind(revision)
    .bind(&installed.recipe_revision)
    .bind(installed.backend.map(Backend::name))
    .bind(&installed.recipe.compose)
    .bind(&installed.recipe.example)
    .bind(installed.installed_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// The installs of a device that are still bound to it, by name and application. A row that
/// this hub does not read is left out.
pub(super) async fn of_device(db: &PgPool, device: DeviceId) -> sqlx::Result<Vec<Installed>> {
    let rows: Vec<Row> = sqlx::query_as(
        "select application_id, device_id, entry_id, name, version, revision, recipe_revision, \
         backend, compose, environment_example, installed_at \
         from catalogue.installs where device_id = $1 order by name, application_id",
    )
    .bind(device)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().filter_map(installed_of).collect())
}
