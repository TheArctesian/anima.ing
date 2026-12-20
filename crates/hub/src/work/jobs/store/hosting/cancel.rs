//! The attempts of an `application_apply` that the hub offered with the mark
//! `applicationApplyCancelV1`: only their holder can cancel, and the cancel that the operator
//! asked is kept here, not in `jobs.stop_reason`, so that the hub before migration 1135 reads each
//! row of `jobs.jobs` (K10 Section 6.4.6, HOST-070, ROL-034).
use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::work::jobs::{Error, Job};

/// What the hub keeps of the cancel of the current attempt of an apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::work::jobs) struct Offer {
    /// The attempt was offered with the mark: its holder can cancel it.
    pub(in crate::work::jobs) holder_cancels: bool,
    /// The operator asked the cancel of the attempt.
    pub(in crate::work::jobs) asked: bool,
}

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

/// The offer of the current attempt of `job`.
pub(in crate::work::jobs) async fn offer_of(
    conn: &mut PgConnection,
    job: &Job,
) -> Result<Offer, Error> {
    let asked: Option<bool> = sqlx::query_scalar(
        "SELECT asked_at IS NOT NULL FROM jobs.application_apply_cancel_offers
          WHERE job_id = $1 AND attempt = $2",
    )
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .fetch_optional(conn)
    .await?;
    Ok(asked.map_or_else(Offer::default, |asked| Offer {
        holder_cancels: true,
        asked,
    }))
}

/// Keep the cancel of the current attempt of `job`; false when it was asked before, or when the
/// attempt was offered with no mark.
pub(in crate::work::jobs) async fn ask(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let changed = sqlx::query(
        "UPDATE jobs.application_apply_cancel_offers SET asked_at = $3
          WHERE job_id = $1 AND attempt = $2 AND asked_at IS NULL",
    )
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .bind(now)
    .execute(conn)
    .await?;
    Ok(changed.rows_affected() == 1)
}
