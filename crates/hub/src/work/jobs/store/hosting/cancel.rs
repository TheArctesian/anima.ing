//! The attempts of an `application_apply` that the hub offered with the mark
//! `applicationApplyCancelV1`: only their holder can cancel (K10 Section 6.4.6, HOST-070).
use sqlx::PgConnection;

use crate::work::jobs::{Error, Job};

/// Keep that the attempt of `job` was offered to a holder that can cancel it.
pub(in crate::work::jobs) async fn offered(
    conn: &mut PgConnection,
    job: &Job,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO jobs.application_apply_cancel_offers (job_id, attempt) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether the holder of the current attempt of `job` can cancel it.
pub(in crate::work::jobs) async fn holder_cancels(
    conn: &mut PgConnection,
    job: &Job,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM jobs.application_apply_cancel_offers
                         WHERE job_id = $1 AND attempt = $2)",
    )
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .fetch_one(conn)
    .await?)
}
