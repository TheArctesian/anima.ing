//! Recheck the stored holder before granting device effects for queued work or a live ticket.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, Postgres, TransactionManager as _};

use crate::{
    clock::Clock,
    fleet::access::tokens::{TokenKind, idled_out, usable},
    ids::{OperatorId, TokenId},
};

#[derive(FromRow)]
struct Grant {
    expires_at: Option<DateTime<Utc>>,
    idle_seconds: Option<i32>,
    last_used_at: Option<DateTime<Utc>>,
}

/// Lock the exact stored holder until the caller's transaction commits. No credential is read.
/// A concurrent revoke or permission edit is ordered with the effect authorized by this check.
///
/// # Errors
/// The caller did not provide a transaction, or the token row cannot be read.
pub(crate) async fn lease_token_is_active(
    conn: &mut PgConnection,
    holder: (OperatorId, TokenId, TokenKind),
    clock: &dyn Clock,
) -> Result<bool, sqlx::Error> {
    Ok(lease_token_deadline(conn, holder, clock).await?.is_some())
}

/// The locked token's earliest expiry, or the latest representable instant for a live unbounded
/// token. The caller clips a pending effect to this deadline.
///
/// # Errors
/// The holder cannot be read inside the caller's transaction.
pub(crate) async fn lease_token_deadline(
    conn: &mut PgConnection,
    (account, token, kind): (OperatorId, TokenId, TokenKind),
    clock: &dyn Clock,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    if !matches!(
        kind,
        TokenKind::Login | TokenKind::Browser | TokenKind::ApiKey
    ) {
        return Ok(None);
    }
    if <Postgres as sqlx::Database>::TransactionManager::get_transaction_depth(conn) == 0 {
        return Err(sqlx::Error::Protocol(
            "device lease authorization requires a transaction".into(),
        ));
    }
    let grant: Option<Grant> = sqlx::query_as(
        "SELECT expires_at, idle_seconds, last_used_at FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND kind = $3 AND scope = 'write'
           AND (kind <> 'api_key' OR 'DEVICE_LEASE' = ANY(permissions))
         FOR SHARE",
    )
    .bind(token)
    .bind(account)
    .bind(kind.as_str())
    .fetch_optional(conn)
    .await?;
    let now = clock.now();
    Ok(grant
        .filter(|row| {
            row.expires_at.is_none_or(|at| usable(at, now))
                && !idled_out(row.idle_seconds, row.last_used_at, now)
        })
        .map(|row| {
            let idle_expiry = row
                .idle_seconds
                .zip(row.last_used_at)
                .and_then(|(seconds, used)| {
                    used.checked_add_signed(TimeDelta::seconds(i64::from(seconds)))
                });
            [row.expires_at, idle_expiry]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(DateTime::<Utc>::MAX_UTC)
        }))
}
