use chrono::{DateTime, Utc};
use sha2::{Digest as _, Sha256};
use sqlx::{PgConnection, PgExecutor};

use crate::clock::Clock;

use super::{Admission, Attempt, Check, Key, RECEIPT_AGE, ResultState};
use crate::fleet::device_leases::{Error, store};
use crate::ids::OperatorId;

struct Receipt {
    state: ResultState,
    fingerprint: Vec<u8>,
    expires_at: DateTime<Utc>,
}

/// Admission and its receipt share the lease transaction. No input is sent inside it.
///
/// # Errors
/// Returns a storage error when the receipt cannot be checked or committed. The inner error
/// means the lease or observation cannot accept this operation.
pub async fn admit_in(
    conn: &mut PgConnection,
    check: Check<'_>,
    clock: &dyn Clock,
) -> Result<Result<Admission, Error>, sqlx::Error> {
    let key = check.key();
    if key.operation.is_nil() || check.request.observation.is_nil() {
        return Ok(Err(Error::Validation));
    }
    let now = match store::edit_in(conn, key.account, |book| {
        let now = clock.now();
        book.ready(check.caller, check.scope, now)?;
        Ok(now)
    })
    .await?
    {
        Ok(now) => now,
        Err(error) => return Ok(Err(error)),
    };
    let fingerprint = fingerprint(check.request);
    if let Some(prior) = receipt(conn, key, now).await? {
        return Ok(if prior.fingerprint == fingerprint {
            Ok(Admission::Existing(prior.state))
        } else {
            Err(Error::Conflict)
        });
    }
    if let Err(error) = check.current(now) {
        return Ok(Err(error));
    }
    let expires_at = now
        .checked_add_signed(RECEIPT_AGE)
        .ok_or_else(|| sqlx::Error::Protocol("input receipt expiry is out of range".into()))?;
    let reserved = sqlx::query_scalar::<_, DateTime<Utc>>(
        "INSERT INTO devices.device_lease_input_receipts \
         (account_id,token_id,lease_id,generation,operation_id,fingerprint,result,expires_at) \
         VALUES ($1,$2,$3,$4,$5,$6,'pending',$7) \
         ON CONFLICT (account_id,token_id,lease_id,generation,operation_id) DO UPDATE \
           SET fingerprint = EXCLUDED.fingerprint, result = 'pending', expires_at = EXCLUDED.expires_at \
         WHERE devices.device_lease_input_receipts.expires_at <= $8 RETURNING expires_at",
    ).bind(key.account).bind(key.token).bind(key.scope.lease).bind(key.scope.generation)
        .bind(key.operation).bind(fingerprint.as_slice()).bind(expires_at).bind(now)
        .fetch_optional(conn).await?;
    let Some(expires_at) = reserved else {
        return Ok(Err(Error::Conflict));
    };
    Ok(Ok(Admission::Dispatch(Attempt {
        key,
        fingerprint,
        expires_at,
    })))
}

/// Preserve the first settled result. Completing a receipt can never schedule a new action.
///
/// # Errors
/// Returns a storage error on persistence failure. The inner error means the result is invalid
/// or the retained operation no longer matches.
pub async fn complete_in(
    conn: &mut PgConnection,
    attempt: &Attempt,
    outcome: ResultState,
    clock: &dyn Clock,
) -> Result<Result<ResultState, Error>, sqlx::Error> {
    let key = attempt.key;
    store::lock_in(conn, key.account).await?;
    let Some(prior) = receipt(conn, key, clock.now()).await? else {
        return Ok(Err(Error::NotFound));
    };
    if prior.fingerprint != attempt.fingerprint
        || prior.expires_at != attempt.expires_at
        || outcome == ResultState::Pending
    {
        return Ok(Err(Error::Conflict));
    }
    if prior.state != ResultState::Pending {
        return Ok(Ok(prior.state));
    }
    sqlx::query(
        "UPDATE devices.device_lease_input_receipts SET result = $6 \
         WHERE account_id = $1 AND token_id = $2 AND lease_id = $3 AND generation = $4 AND operation_id = $5",
    ).bind(key.account).bind(key.token).bind(key.scope.lease).bind(key.scope.generation)
        .bind(key.operation).bind(outcome.as_str()).execute(conn).await?;
    Ok(Ok(outcome))
}

fn fingerprint(request: super::Request) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(request.observation.as_bytes());
    hash.update(request.fingerprint);
    hash.finalize().into()
}

async fn receipt(
    conn: &mut PgConnection,
    key: Key,
    now: DateTime<Utc>,
) -> Result<Option<Receipt>, sqlx::Error> {
    let stored = sqlx::query_as::<_, (Vec<u8>, String, DateTime<Utc>)>(
        "SELECT fingerprint, result, expires_at FROM devices.device_lease_input_receipts \
         WHERE account_id = $1 AND token_id = $2 AND lease_id = $3 AND generation = $4 \
           AND operation_id = $5 AND expires_at > $6",
    )
    .bind(key.account)
    .bind(key.token)
    .bind(key.scope.lease)
    .bind(key.scope.generation)
    .bind(key.operation)
    .bind(now)
    .fetch_optional(conn)
    .await?;
    stored
        .map(|(fingerprint, result, expires_at)| {
            ResultState::parse(&result)
                .map(|state| Receipt {
                    state,
                    fingerprint,
                    expires_at,
                })
                .ok_or_else(|| sqlx::Error::Protocol("unknown device input receipt state".into()))
        })
        .transpose()
}

/// # Errors
/// Returns an error if expired receipts could not be removed.
pub async fn reap<'e>(
    executor: impl PgExecutor<'e>,
    account: OperatorId,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query("DELETE FROM devices.device_lease_input_receipts WHERE account_id = $1 AND expires_at <= $2")
        .bind(account).bind(now).execute(executor).await?.rows_affected())
}
