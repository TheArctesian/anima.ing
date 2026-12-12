//! Validate and freeze the installation scopes issued with one opted-in key (H82).

use async_graphql::{ID, InputObject, Object};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    api_errors::FieldError,
    clock::Clock,
    ids::{ApiKeyId, DeviceId, OperatorId, TokenId},
};

use super::{Error, MadeFor, Permission, Scope, Wanted};

#[derive(InputObject)]
pub struct ApplicationHistoryScopeInput {
    pub(super) application_id: ID,
    pub(super) device_id: ID,
    pub(super) expires_at: DateTime<Utc>,
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ApplicationHistoryScope {
    pub(super) application_id: Uuid,
    pub(super) device_id: DeviceId,
    pub(super) expires_at: DateTime<Utc>,
}

#[Object]
impl ApplicationHistoryScope {
    async fn application_id(&self) -> ID {
        ID(self.application_id.to_string())
    }

    async fn device_id(&self) -> ID {
        ID::from(self.device_id)
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }
}

fn canonical(id: &ID) -> Option<Uuid> {
    let parsed = id.parse::<Uuid>().ok()?;
    (!parsed.is_nil() && parsed.to_string() == id.as_str()).then_some(parsed)
}

fn invalid(message: &'static str) -> Error {
    Error::Invalid(vec![FieldError::new("applicationHistory", message)])
}

pub(super) fn checked(
    wanted: &Wanted,
    input: Option<Vec<ApplicationHistoryScopeInput>>,
) -> Result<Vec<ApplicationHistoryScope>, Error> {
    checked_for(
        wanted,
        input,
        (Permission::ApplicationHistory, "applicationHistory"),
    )
}

pub(super) fn checked_for(
    wanted: &Wanted,
    input: Option<Vec<ApplicationHistoryScopeInput>>,
    (permission, field): (Permission, &'static str),
) -> Result<Vec<ApplicationHistoryScope>, Error> {
    let invalid = |message| Error::Invalid(vec![FieldError::new(field, message)]);
    let opted_in = wanted.permissions.contains(&permission);
    let Some(input) = input else {
        return if opted_in {
            Err(invalid("Grant at least one application and machine pair."))
        } else {
            Ok(Vec::new())
        };
    };
    if !opted_in || wanted.scope != Scope::Write || wanted.made_for != MadeFor::Agent {
        let message = if permission == Permission::ApplicationHistory {
            "Choose application history for an opted-in agent WRITE key."
        } else {
            "Choose application configuration for an opted-in agent WRITE key."
        };
        return Err(invalid(message));
    }
    if !(1..=8).contains(&input.len()) {
        return Err(invalid("Grant one to eight application and machine pairs."));
    }
    let mut scopes = Vec::with_capacity(input.len());
    for entry in input {
        let application_id = canonical(&entry.application_id)
            .ok_or_else(|| invalid("Enter an exact application ID."))?;
        let device_id = canonical(&entry.device_id)
            .map(DeviceId::from)
            .ok_or_else(|| invalid("Enter an exact machine ID."))?;
        scopes.push(ApplicationHistoryScope {
            application_id,
            device_id,
            expires_at: entry.expires_at,
        });
    }
    scopes.sort_unstable_by_key(|scope| (Uuid::from(scope.device_id), scope.application_id));
    if scopes.windows(2).any(|pair| {
        pair[0].application_id == pair[1].application_id && pair[0].device_id == pair[1].device_id
    }) {
        return Err(invalid("Grant each application and machine pair once."));
    }
    Ok(scopes)
}

/// On a protected issuance, recheck the operator token and lock its deadline through commit.
pub(super) async fn lock_issuer(
    conn: &mut PgConnection,
    (issuer, owner): (TokenId, OperatorId),
    clock: &dyn Clock,
) -> Result<(), Error> {
    lock_issuer_for(conn, (issuer, owner), clock, "applicationHistory")
        .await
        .map(|_| ())
}

pub(super) async fn lock_issuer_for(
    conn: &mut PgConnection,
    (issuer, owner): (TokenId, OperatorId),
    clock: &dyn Clock,
    field: &'static str,
) -> Result<Option<DateTime<Utc>>, Error> {
    let active: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(
        "SELECT least(expires_at, last_used_at + idle_seconds * interval '1 second')
         FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND scope = 'write' AND kind IN ('login', 'browser')
           AND (idle_seconds IS NULL OR last_used_at IS NOT NULL)
         FOR SHARE",
    )
    .bind(issuer)
    .bind(owner)
    .fetch_optional(conn)
    .await
    .map_err(Error::Database)?;
    active
        .filter(|deadline| deadline.is_none_or(|at| at > clock.now()))
        .ok_or_else(|| {
            let message = if field == "applicationHistory" {
                "Sign in again to grant application history."
            } else {
                "Sign in again to grant application configuration."
            };
            Error::Invalid(vec![FieldError::new(field, message)])
        })
}

/// Store the exact generation for each pair. Any refusal rolls back the key itself.
pub(super) async fn issue(
    conn: &mut PgConnection,
    (id, owner, key_expires_at): (ApiKeyId, OperatorId, DateTime<Utc>),
    scopes: &[ApplicationHistoryScope],
    clock: &dyn Clock,
) -> Result<(), Error> {
    for scope in scopes {
        let alive: Option<DeviceId> =
            sqlx::query_scalar("SELECT id FROM devices.devices WHERE id = $1 FOR KEY SHARE")
                .bind(scope.device_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(Error::Database)?;
        let Some(device) = alive else {
            return Err(invalid(
                "An application and machine pair has no verified installation.",
            ));
        };
        let generation: Option<Uuid> = sqlx::query_scalar(
            "SELECT history_generation FROM jobs.application_machines
             WHERE application_id = $1 AND device_id = $2 AND history_installed FOR SHARE",
        )
        .bind(scope.application_id)
        .bind(device)
        .fetch_optional(&mut *conn)
        .await
        .map_err(Error::Database)?;
        let generation = generation.ok_or_else(|| {
            invalid("An application and machine pair has no verified installation.")
        })?;
        check_deadlines(std::slice::from_ref(scope), key_expires_at, clock.now())?;
        sqlx::query(
            "INSERT INTO jobs.application_history_grants
             (credential_id, operator_id, application_id, device_id, generation, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(owner)
        .bind(scope.application_id)
        .bind(device)
        .bind(generation)
        .bind(scope.expires_at)
        .execute(&mut *conn)
        .await
        .map_err(Error::Database)?;
    }
    Ok(())
}

pub(super) fn check_deadlines(
    scopes: &[ApplicationHistoryScope],
    key_expires_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    if scopes
        .iter()
        .any(|scope| scope.expires_at <= now || scope.expires_at > key_expires_at)
    {
        return Err(invalid(
            "Choose an expiry after now and no later than the key expiry.",
        ));
    }
    Ok(())
}

pub(super) async fn scopes(
    db: &PgPool,
    (id, owner): (ApiKeyId, OperatorId),
) -> Result<Vec<ApplicationHistoryScope>, Error> {
    sqlx::query_as(
        "SELECT application_id, device_id, expires_at FROM jobs.application_history_grants
         WHERE credential_id = $1 AND operator_id = $2 ORDER BY device_id, application_id",
    )
    .bind(id)
    .bind(owner)
    .fetch_all(db)
    .await
    .map_err(Error::Database)
}
