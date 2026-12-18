//! Human-authorized workspace lifecycle; the execution owner remains the admission authority.
mod delivery;
pub mod graphql;
mod private_checkout;
mod project;
mod store;
pub(in crate::fleet) use delivery::poll;
#[cfg(unix)]
pub(super) use store::enqueue as enqueue_continuation;

#[derive(Debug, thiserror::Error)]
pub(in crate::fleet) enum Error {
    #[error("{0}")]
    Refused(&'static str),
    #[error("Workspace lifecycle storage is unavailable.")]
    Database(#[from] sqlx::Error),
    #[error("Workspace lifecycle data is invalid.")]
    Json(#[from] serde_json::Error),
}
type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;

/// Release undelivered phone reservations even if their device never polls
/// again. Keep receipts and ownership so the same request cannot run twice.
pub(super) async fn expire_idle(db: &sqlx::PgPool) -> std::result::Result<(), sqlx::Error> {
    sqlx::query(
        "WITH stale AS (
            SELECT r.request FROM agent_threads.workspace_requests r
            JOIN agent_threads.workspace_owners w USING(device_id,workspace)
            WHERE r.state='queued' AND r.expires_at <= statement_timestamp()
              AND w.phone_project IS NOT NULL AND NOT w.deleted
              AND r.receipt IS NULL AND r.payload->'action'->>'kind'='prepare'
              AND r.checkout_binding IS NULL AND r.payload->'action'->>'source' IS NULL
            ORDER BY r.expires_at, r.request LIMIT 128 FOR UPDATE OF r SKIP LOCKED
        )
        UPDATE agent_threads.workspace_requests r SET state='expired'
        FROM stale WHERE r.request=stale.request AND r.state='queued'",
    )
    .execute(db)
    .await?;
    Ok(())
}
