//! The `distribution` column of `devices` (DEV-016); written by SSH collection and daemon pushes.

use sqlx::PgExecutor;

use crate::{
    fleet::devices::{Distribution, Error, MetricsSource},
    ids::DeviceId,
};

pub(in crate::fleet::devices) async fn set_distribution(
    db: impl PgExecutor<'_>,
    id: DeviceId,
    distribution: &Distribution,
    source: Option<MetricsSource>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE devices.devices SET distribution = $2 \
         WHERE id = $1 AND os = 'linux' AND distribution IS DISTINCT FROM $2 \
             AND ($3::text IS NULL OR metrics_source = $3)",
    )
    .bind(id)
    .bind(distribution.as_str())
    .bind(source.map(MetricsSource::as_str))
    .execute(db)
    .await?;
    Ok(())
}
