//! The model key (task L1-9, model-request Section 3.1, R-NEW-modelkeyoverlap): the operational
//! key `model-key`, whose values the hub makes. The operator reads it, rotates it (the old
//! value works for one more hour) or revokes it (the old value ends at once).
//!
//! Pure: `value`, `overlap`. The rest calls the public functions of the operational keys.

pub mod graphql;
mod overlap;
mod trail;
mod value;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

pub use overlap::previous_ends_at;
pub use value::{BYTES, format};

use crate::fleet::{
    credentials::{
        Secret, Vault,
        operational::{self, Metadata, NewKey, OperationalKey, VersionState},
    },
    events::Trail,
};

/// The name of the operational key.
pub const NAME: &str = "model-key";

/// What the hub tells about the key; never the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelKey {
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub previous_ends_at: Option<DateTime<Utc>>,
}

/// No `Debug`: it holds the value.
pub struct Revealed {
    pub version: i32,
    pub value: Secret,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Key(#[from] operational::Error),
    #[error("the system gives no random bytes")]
    Random(#[from] getrandom::Error),
}

impl ModelKey {
    fn of(key: &OperationalKey) -> Option<Self> {
        let active = key
            .versions
            .iter()
            .find(|version| version.state == VersionState::Active)?;
        Some(Self {
            version: active.number,
            created_at: active.created_at,
            previous_ends_at: previous_ends_at(&key.versions),
        })
    }
}

/// The active version; `None` when the key is not made yet.
///
/// # Errors
/// [`Error::Key`] when the read fails.
pub async fn show(db: &PgPool, now: DateTime<Utc>) -> Result<Option<ModelKey>, Error> {
    let key = operational::key(db, NAME, now).await?;
    Ok(key.as_ref().and_then(ModelKey::of))
}

/// The value of the active version, made first when there is none. One audit entry, with no
/// value.
///
/// # Errors
/// [`Error`] when a read, a write or the random source fails.
pub async fn reveal(
    conn: &mut PgConnection,
    vault: &Vault,
    trail: Trail<'_>,
) -> Result<Revealed, Error> {
    let mut found = operational::active_value(conn, vault, NAME).await?;
    if found.is_none() {
        make(conn, vault, &trail).await?;
        found = operational::active_value(conn, vault, NAME).await?;
    }
    let opened = found.ok_or(operational::Error::NoActiveVersion)?;
    trail
        .write(conn, trail::revealed(opened.key, opened.version))
        .await
        .map_err(operational::Error::from)?;
    Ok(Revealed {
        version: opened.version,
        value: opened.value,
    })
}

/// A new value with the next version number; the old version is `superseded`.
///
/// # Errors
/// [`Error`] when a read, a write or the random source fails.
pub async fn rotate(
    conn: &mut PgConnection,
    vault: &Vault,
    trail: Trail<'_>,
) -> Result<ModelKey, Error> {
    made(&make(conn, vault, &trail).await?)
}

/// Ends the active version as `revoked` and makes a new value, in the caller's transaction.
///
/// # Errors
/// [`Error`] when a read, a write or the random source fails.
pub async fn revoke(
    conn: &mut PgConnection,
    vault: &Vault,
    trail: Trail<'_>,
) -> Result<ModelKey, Error> {
    match operational::revoke(conn, NAME, trail.clone()).await {
        Ok(_) | Err(operational::Error::UnknownKey | operational::Error::NoActiveVersion) => {}
        Err(error) => return Err(error.into()),
    }
    made(&make(conn, vault, &trail).await?)
}

fn made(key: &OperationalKey) -> Result<ModelKey, Error> {
    ModelKey::of(key).ok_or_else(|| operational::Error::NoActiveVersion.into())
}

/// A new active version: the first one makes the key.
async fn make(
    conn: &mut PgConnection,
    vault: &Vault,
    trail: &Trail<'_>,
) -> Result<OperationalKey, Error> {
    let asked = (NAME, value::fresh()?, false);
    match operational::rotate(conn, vault, asked, trail.clone()).await {
        Ok(ending) => Ok(ending.key),
        Err(operational::Error::UnknownKey) => {
            let new = NewKey {
                name: NAME.to_owned(),
                metadata: metadata(),
                value: value::fresh()?,
            };
            Ok(operational::create(conn, vault, new, trail.clone()).await?)
        }
        Err(error) => Err(error.into()),
    }
}

fn metadata() -> Metadata {
    Metadata {
        provider: "Anima".to_owned(),
        purpose: "The model key that callers send to the model address".to_owned(),
        ..Metadata::default()
    }
}
