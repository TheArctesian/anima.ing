//! The upstreams that the operator connected. A key leaves the vault only in [`key`] (MGW-005).

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{key as sealed, reading::Fault, store, upstream::Upstream};
use crate::{
    fleet::{
        credentials::{
            self, Secret, Vault, clear_source_secret, load_source_secret, store_source_secret,
        },
        events::{self, AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::{SourceAccountId, SourceSecretId, UpstreamId},
};

const MAX_NAME: usize = 32;
const MAX_MODELS: usize = 200;
const MAX_MODEL: usize = 200;

/// Messages are fixed text: no key and no address (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Use 1 to 32 small letters, digits and hyphens for the name.")]
    Name,
    #[error("An upstream has this name already.")]
    NameTaken,
    #[error("No upstream has this name.")]
    Unknown,
    #[error("Agree that prompts for these models go through this hub to the provider.")]
    NotAgreed,
    #[error("Use at most 200 models, each with 1 to 200 visible characters and no space.")]
    Models,
    #[error(transparent)]
    Key(#[from] sealed::Refusal),
    #[error(transparent)]
    Provider(#[from] Fault),
    #[error("The stored key does not belong to this upstream. Connect it again.")]
    KeyElsewhere,
    #[error("the key cannot be sealed or opened")]
    Sealing(#[from] credentials::Error),
    #[error("the audit log or the event log cannot be written")]
    Trail(#[from] events::Error),
    #[error("the store of the upstreams is unavailable")]
    Database(#[from] sqlx::Error),
}

#[derive(Clone, Debug)]
pub struct Connection {
    pub id: UpstreamId,
    /// The first part of the name of each of its models (MGW-007).
    pub name: String,
    pub upstream: Upstream,
    pub(super) secret: SourceSecretId,
    /// When the operator agreed that prompts go to this provider (MGW-022).
    pub agreed_at: DateTime<Utc>,
    pub connected_at: DateTime<Utc>,
    /// The models that the operator offers to programs, by their names at the provider.
    pub models: Vec<String>,
}

/// What the operator gave to connect an upstream.
pub struct Connecting<'a> {
    pub name: &'a str,
    pub upstream: Upstream,
    pub key: &'a str,
    pub agreed: bool,
}

fn vault_id(id: UpstreamId) -> SourceAccountId {
    SourceAccountId::from(Uuid::from(id))
}

fn is_name(name: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let bytes = name.as_bytes();
    (1..=MAX_NAME).contains(&bytes.len())
        && bytes.iter().all(|&byte| plain(byte) || byte == b'-')
        && bytes.first().copied().is_some_and(plain)
        && bytes.last().copied().is_some_and(plain)
}

fn entry(action: AuditAction, connection: &Connection, verb: &str) -> TrailEntry {
    let (kind, _) = connection.upstream.stored();
    TrailEntry {
        source: Source::Access,
        severity: Severity::Info,
        device: None,
        message: format!("{verb} the model provider {}.", connection.name),
        action,
        target: AuditTarget::Upstream(connection.id),
        change: json!({ "name": connection.name, "kind": kind }),
    }
}

/// # Errors
/// [`Error::Database`].
pub async fn all(db: &PgPool) -> Result<Vec<Connection>, Error> {
    Ok(store::all(db).await?)
}

/// # Errors
/// `Unknown` or `Database`.
pub async fn named(db: &PgPool, name: &str) -> Result<Connection, Error> {
    store::named(db, name).await?.ok_or(Error::Unknown)
}

/// What can be refused before the provider is asked.
///
/// # Errors
/// `Name`, `NotAgreed` or `Key`.
pub(super) fn check(asked: &Connecting<'_>) -> Result<(), Error> {
    if !is_name(asked.name.trim()) {
        return Err(Error::Name);
    }
    if !asked.agreed {
        return Err(Error::NotAgreed);
    }
    Ok(sealed::check(asked.key)?)
}

/// Seals the key and stores the upstream, in the transaction of the caller.
///
/// # Errors
/// `Name`, `NotAgreed`, `NameTaken`, `Key`, `Sealing`, `Trail` or `Database`.
pub async fn connect(
    conn: &mut PgConnection,
    vault: &Vault,
    asked: Connecting<'_>,
    (trail, now): (Trail<'_>, DateTime<Utc>),
) -> Result<Connection, Error> {
    check(&asked)?;
    let name = asked.name.trim();
    if store::named(&mut *conn, name).await?.is_some() {
        return Err(Error::NameTaken);
    }
    let id = UpstreamId::from(Uuid::now_v7());
    let secret = sealed::to_secret(&asked.upstream, asked.key)?;
    let secret = store_source_secret(&mut *conn, vault, vault_id(id), secret).await?;
    let connection = Connection {
        id,
        name: name.to_owned(),
        upstream: asked.upstream,
        secret,
        agreed_at: now,
        connected_at: now,
        models: Vec::new(),
    };
    store::insert(&mut *conn, &connection)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(cause) if cause.is_unique_violation() => Error::NameTaken,
            _ => Error::Database(error),
        })?;
    let entry = entry(AuditAction::Create, &connection, "Connected");
    trail.write(&mut *conn, entry).await?;
    Ok(connection)
}

/// A name that can be a part of `<upstream>/<model>` and of a JSON body as it is.
pub(super) fn is_model(name: &str) -> bool {
    (1..=MAX_MODEL).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_graphic())
}

/// Replaces the models that programs see, in the transaction of the caller.
///
/// # Errors
/// `Models`, `Unknown`, `Trail` or `Database`.
pub async fn offer(
    conn: &mut PgConnection,
    (name, mut models): (&str, Vec<String>),
    trail: Trail<'_>,
) -> Result<Connection, Error> {
    models.sort();
    models.dedup();
    if models.len() > MAX_MODELS || !models.iter().all(|model| is_model(model)) {
        return Err(Error::Models);
    }
    let mut connection = store::named(&mut *conn, name)
        .await?
        .ok_or(Error::Unknown)?;
    if !store::offer(&mut *conn, connection.id, &models).await? {
        return Err(Error::Unknown);
    }
    let mut entry = entry(AuditAction::Update, &connection, "Chose the models of");
    entry.change = json!({ "name": connection.name, "models": models });
    trail.write(&mut *conn, entry).await?;
    connection.models = models;
    Ok(connection)
}

/// Forgets the upstream and its key, in the transaction of the caller.
///
/// # Errors
/// `Unknown`, `Sealing`, `Trail` or `Database`.
pub async fn disconnect(
    conn: &mut PgConnection,
    name: &str,
    trail: Trail<'_>,
) -> Result<(), Error> {
    let connection = store::named(&mut *conn, name)
        .await?
        .ok_or(Error::Unknown)?;
    if !store::delete(&mut *conn, connection.id).await? {
        return Err(Error::Unknown);
    }
    clear_source_secret(&mut *conn, (connection.secret, vault_id(connection.id))).await?;
    let entry = entry(AuditAction::Delete, &connection, "Disconnected");
    Ok(trail.write(&mut *conn, entry).await?)
}

/// The key for one request. Nothing keeps it after the request.
///
/// # Errors
/// `KeyElsewhere` or `Sealing`.
pub async fn key(db: &PgPool, vault: &Vault, connection: &Connection) -> Result<Secret, Error> {
    let from = (connection.secret, vault_id(connection.id));
    let secret = load_source_secret(db, vault, from).await?;
    sealed::from_secret(&secret, &connection.upstream).ok_or(Error::KeyElsewhere)
}

#[cfg(test)]
mod tests;
