//! The SQL of the records of challenges `DNS-01` that the hub wrote and has not removed yet
//! (Section 12.5, task H22). A row lives from the write of its record to its removal, so a
//! restart keeps it.

use sqlx::PgExecutor;

use crate::work::routes::Error;

/// The identifiers of the records of `zone` that wait for removal, oldest first.
pub(in crate::work::routes) async fn challenge_records(
    db: impl PgExecutor<'_>,
    zone: &str,
) -> Result<Vec<String>, Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT record_id FROM routes.acme_challenge_record WHERE zone = $1 \
         ORDER BY created_at, record_id",
    )
    .bind(zone)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Keeps a record that the hub wrote; one that is already kept stays.
pub(in crate::work::routes) async fn keep_challenge_record(
    db: impl PgExecutor<'_>,
    zone: &str,
    record_id: &str,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO routes.acme_challenge_record (zone, record_id) VALUES ($1, $2) \
         ON CONFLICT (zone, record_id) DO NOTHING",
    )
    .bind(zone)
    .bind(record_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Forgets a record that the zone removed.
pub(in crate::work::routes) async fn forget_challenge_record(
    db: impl PgExecutor<'_>,
    zone: &str,
    record_id: &str,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM routes.acme_challenge_record WHERE zone = $1 AND record_id = $2")
        .bind(zone)
        .bind(record_id)
        .execute(db)
        .await?;
    Ok(())
}
