//! The ACME account of the hub (Section 12.5, OD-HOST-44 as R-NEW-odhost44 decides it): one for
//! each hub and each directory, held by that hub and never by the cloud service. Its key is made
//! at the first order and kept sealed in the data of the hub (SEC-003). The hub registers the
//! account at most once in each hour, also after a failed registration, so a hub adds at most one
//! new account to the shared limit of the address of the pool each hour (SF-228).

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::{IssueError, jws::AccountKey};
use crate::{
    fleet::credentials::{Sealed, Vault},
    work::routes::store,
};

/// The time between two registrations of the account of one directory.
pub const REGISTER_EVERY: TimeDelta = TimeDelta::hours(1);

/// The account of the hub at one directory: its key, and its address once it is registered.
pub struct Account {
    pub key: AccountKey,
    pub url: Option<String>,
}

/// Where the account is kept: the database and the seal of the hub.
#[derive(Clone, Copy)]
pub struct Keeping<'a> {
    pub db: &'a PgPool,
    pub vault: &'a Vault,
}

/// The account of `directory`; a new key, sealed and kept, when the hub has none.
///
/// # Errors
/// [`IssueError::Account`] when the key cannot be made, sealed, kept or opened.
pub async fn load(
    keeping: Keeping<'_>,
    directory: &str,
    now: DateTime<Utc>,
) -> Result<Account, IssueError> {
    if store::acme_account(keeping.db, directory)
        .await
        .map_err(|_| IssueError::Account)?
        .is_none()
    {
        let key = AccountKey::generate().map_err(|_| IssueError::Account)?;
        let sealed = keeping
            .vault
            .seal(key.pkcs8(), context(directory).as_bytes())
            .map_err(|_| IssueError::Account)?;
        store::insert_acme_key(keeping.db, directory, &sealed.to_bytes(), now)
            .await
            .map_err(|_| IssueError::Account)?;
    }
    // Read again: a key that a different task kept first wins.
    let stored = store::acme_account(keeping.db, directory)
        .await
        .map_err(|_| IssueError::Account)?
        .ok_or(IssueError::Account)?;
    let sealed = Sealed::from_bytes(&stored.sealed_key).map_err(|_| IssueError::Account)?;
    let pkcs8 = keeping
        .vault
        .open(&sealed, context(directory).as_bytes())
        .map_err(|_| IssueError::Account)?;
    let key = AccountKey::from_pkcs8(pkcs8).map_err(|_| IssueError::Account)?;
    Ok(Account {
        key,
        url: stored.url,
    })
}

/// Takes the one registration of the hour for `directory`.
///
/// # Errors
/// [`IssueError::AccountWaits`] when a registration started within [`REGISTER_EVERY`];
/// [`IssueError::Account`] when the database fails.
pub async fn take_registration(
    db: &PgPool,
    directory: &str,
    now: DateTime<Utc>,
) -> Result<(), IssueError> {
    let taken = store::take_acme_attempt(db, directory, now - REGISTER_EVERY, now)
        .await
        .map_err(|_| IssueError::Account)?;
    if taken {
        Ok(())
    } else {
        Err(IssueError::AccountWaits)
    }
}

/// Keeps the address of the registered account.
///
/// # Errors
/// [`IssueError::Account`] when the database fails.
pub async fn registered(
    db: &PgPool,
    (directory, url): (&str, &str),
    now: DateTime<Utc>,
) -> Result<(), IssueError> {
    store::acme_registered(db, directory, url, now)
        .await
        .map_err(|_| IssueError::Account)
}

/// The context that binds the sealed key to its directory, so a key moved to a different row
/// does not open (SEC-003).
fn context(directory: &str) -> String {
    format!("anima/routes/acme-account/v1/{directory}")
}
