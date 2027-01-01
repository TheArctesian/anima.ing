//! A model address has its own credential and a device-bound API.

mod catalog;
pub(crate) mod cloud_use;
mod demand;
pub mod graphql;
pub(crate) mod operator;
mod route;
mod stop;
mod usage;

use axum::http::{HeaderMap, header::AUTHORIZATION};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{fleet::credentials::Secret, ids::DeviceId};

const PREFIX: &str = "anima-ma-";
const RANDOM_BYTES: usize = 32;
const ENCODED_LEN: usize = 43;

type Hash = [u8; RANDOM_BYTES];

pub(super) struct Bound {
    device: DeviceId,
    hash: Hash,
}

/// Select the isolated GraphQL schema as soon as this credential namespace appears. Duplicate
/// authorization headers do not fall back to cookie authentication.
pub(crate) fn presented(headers: &HeaderMap) -> Option<&str> {
    let mut values = headers.get_all(AUTHORIZATION).iter();
    let first = values.next()?;
    let mut values = values.peekable();
    if values.peek().is_some() {
        return std::iter::once(first)
            .chain(values)
            .any(|value| value.to_str().ok().and_then(namespaced).is_some())
            .then_some("");
    }
    namespaced(first.to_str().ok()?)
}

fn namespaced(value: &str) -> Option<&str> {
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    token.trim().strip_prefix(PREFIX)
}

fn digest(encoded: &str) -> Option<Hash> {
    if encoded.len() != ENCODED_LEN {
        return None;
    }
    let mut bytes = Zeroizing::new([0; RANDOM_BYTES]);
    let len = URL_SAFE_NO_PAD.decode_slice(encoded, bytes.as_mut()).ok()?;
    (len == RANDOM_BYTES).then(|| Sha256::digest(bytes.as_ref()).into())
}

async fn authenticate(db: &PgPool, encoded: &str) -> Result<Option<Bound>, sqlx::Error> {
    let Some(hash) = digest(encoded) else {
        return Ok(None);
    };
    let device = sqlx::query_scalar::<_, Uuid>(
        "SELECT device_id FROM compute.model_address_credentials WHERE token_hash = $1",
    )
    .bind(hash.as_slice())
    .fetch_optional(db)
    .await?;
    Ok(device.map(|device| Bound {
        device: DeviceId::from(device),
        hash,
    }))
}

/// The computer that the credential in `headers` is bound to. Only the credential of a model
/// address counts here: no login, cookie or API key.
pub(crate) async fn computer_of(
    db: &PgPool,
    headers: &HeaderMap,
) -> Result<Option<DeviceId>, sqlx::Error> {
    let Some(encoded) = presented(headers) else {
        return Ok(None);
    };
    Ok(authenticate(db, encoded).await?.map(|bound| bound.device))
}

impl Bound {
    async fn lock(&self, conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
        Ok(sqlx::query_scalar::<_, Uuid>(
            "SELECT device_id FROM compute.model_address_credentials
             WHERE device_id = $1 AND token_hash = $2 FOR UPDATE",
        )
        .bind(Uuid::from(self.device))
        .bind(self.hash.as_slice())
        .fetch_optional(conn)
        .await?
        .is_some())
    }

    async fn mark_fetched(
        &self,
        conn: &mut PgConnection,
        version: i32,
        now: DateTime<Utc>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE compute.model_address_credentials SET fetched_version = $2, fetched_at = $3
             WHERE device_id = $1",
        )
        .bind(Uuid::from(self.device))
        .bind(version)
        .bind(now)
        .execute(conn)
        .await?;
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
enum IssueError {
    #[error("the system gives no random bytes")]
    Random(#[from] getrandom::Error),
    #[error("the model address credential could not be encoded")]
    Encoding,
    #[error("the model address credential could not be stored")]
    Database(#[from] sqlx::Error),
}

// The unique insert serializes first use with both manual rotation and other windows.
// Keep this marker when the credential is revoked, even after audit retention expires.
async fn reserve_registration(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
    first: bool,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query(
        "INSERT INTO compute.model_address_registrations (device_id)
         SELECT d.id FROM devices.devices d WHERE d.id = $1
           AND (NOT $2 OR EXISTS (
               SELECT 1 FROM metrics.daemons m
               WHERE m.device_id = d.id AND m.expires_at > $3
               FOR SHARE
           ))
         ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::from(device))
    .bind(first)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(inserted.rows_affected() == 1)
}

async fn issue(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
    first: bool,
) -> Result<Option<Secret>, IssueError> {
    let mut bytes = Zeroizing::new([0u8; RANDOM_BYTES]);
    getrandom::fill(bytes.as_mut())?;
    let hash: Hash = Sha256::digest(bytes.as_ref()).into();
    let inserted = sqlx::query(
        "INSERT INTO compute.model_address_credentials (device_id, token_hash, issued_at)
         SELECT id, $2, $3 FROM devices.devices WHERE id = $1
         ON CONFLICT (device_id) DO UPDATE SET token_hash = EXCLUDED.token_hash,
            issued_at = EXCLUDED.issued_at, fetched_version = NULL, fetched_at = NULL WHERE NOT $4",
    )
    .bind(Uuid::from(device))
    .bind(hash.as_slice())
    .bind(now)
    .bind(first)
    .execute(conn)
    .await?;
    if inserted.rows_affected() == 0 {
        return Ok(None);
    }
    let mut value = Zeroizing::new(vec![0; PREFIX.len() + ENCODED_LEN]);
    value[..PREFIX.len()].copy_from_slice(PREFIX.as_bytes());
    let written = URL_SAFE_NO_PAD
        .encode_slice(bytes.as_ref(), &mut value[PREFIX.len()..])
        .map_err(|_| IssueError::Encoding)?;
    debug_assert_eq!(written, ENCODED_LEN);
    Ok(Some(Secret::new(std::mem::take(&mut *value))))
}

async fn revoke(conn: &mut PgConnection, device: DeviceId) -> Result<bool, sqlx::Error> {
    Ok(
        sqlx::query("DELETE FROM compute.model_address_credentials WHERE device_id = $1")
            .bind(Uuid::from(device))
            .execute(conn)
            .await?
            .rows_affected()
            != 0,
    )
}
