//! The SQL of the ACME account of the hub: its sealed key, its address at the authority and the
//! time of its last registration, which allows one registration each hour (Section 12.5, task H22).

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;

use crate::work::routes::Error;

/// The account of one directory, as stored.
pub(in crate::work::routes) struct StoredAccount {
    pub sealed_key: Vec<u8>,
    pub url: Option<String>,
}

/// The account of `directory`, if the hub has one.
pub(in crate::work::routes) async fn acme_account(
    db: impl PgExecutor<'_>,
    directory: &str,
) -> Result<Option<StoredAccount>, Error> {
    let row: Option<(Vec<u8>, Option<String>)> = sqlx::query_as(
        "SELECT sealed_key, account_url FROM routes.acme_account WHERE directory_url = $1",
    )
    .bind(directory)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(sealed_key, url)| StoredAccount { sealed_key, url }))
}

/// Keeps a new key for `directory`; a key that is already there stays.
pub(in crate::work::routes) async fn insert_acme_key(
    db: impl PgExecutor<'_>,
    directory: &str,
    sealed_key: &[u8],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO routes.acme_account (directory_url, sealed_key, created_at) \
         VALUES ($1, $2, $3) ON CONFLICT (directory_url) DO NOTHING",
    )
    .bind(directory)
    .bind(sealed_key)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// Takes the one registration of the hour: true when no registration of `directory` started
/// after `since`, and then records `now` as its start, in one statement.
pub(in crate::work::routes) async fn take_acme_attempt(
    db: impl PgExecutor<'_>,
    directory: &str,
    since: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let taken = sqlx::query(
        "UPDATE routes.acme_account SET last_attempt_at = $3 \
         WHERE directory_url = $1 AND account_url IS NULL \
           AND (last_attempt_at IS NULL OR last_attempt_at <= $2)",
    )
    .bind(directory)
    .bind(since)
    .bind(now)
    .execute(db)
    .await?;
    Ok(taken.rows_affected() == 1)
}

/// Records the address of the registered account.
pub(in crate::work::routes) async fn acme_registered(
    db: impl PgExecutor<'_>,
    directory: &str,
    url: &str,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE routes.acme_account SET account_url = $2, registered_at = $3 \
         WHERE directory_url = $1",
    )
    .bind(directory)
    .bind(url)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}
