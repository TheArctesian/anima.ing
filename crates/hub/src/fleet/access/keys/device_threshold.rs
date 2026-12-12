//! One immutable exact device grant for an opted-in disposable Agent WRITE key.

mod origin;

pub(crate) use origin::lock_threshold_request_origin;

use async_graphql::{ID, InputObject};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, MadeFor, Permission, Scope, Wanted};
use crate::{
    api_errors::FieldError,
    ids::{ApiKeyId, DeviceId, OperatorId, TokenId},
};

pub(super) const FIELD: &str = "deviceThresholdScope";

#[derive(InputObject)]
pub(in crate::fleet::access) struct DeviceThresholdScopeInput {
    device_id: ID,
    expires_at: DateTime<Utc>,
}

/// A live profile returned by the Metrics owner in the issuer transaction.
pub(crate) struct ThresholdProfileBinding {
    pub(crate) generation: Uuid,
    pub(crate) expires_at: DateTime<Utc>,
}

#[async_graphql::async_trait::async_trait]
pub(crate) trait ThresholdProfileAdmission: Send + Sync {
    async fn lock_current_profile(
        &self,
        conn: &mut PgConnection,
        device: DeviceId,
    ) -> Result<Option<ThresholdProfileBinding>, sqlx::Error>;
}

#[derive(sqlx::FromRow)]
pub(crate) struct LiveGrant {
    pub(crate) expires_at: DateTime<Utc>,
    pub(crate) profile_generation: Uuid,
}

pub(super) struct DeviceThresholdScope {
    pub(super) device: DeviceId,
    pub(super) expires_at: DateTime<Utc>,
}

pub(super) fn checked(
    wanted: &Wanted,
    scope: Option<DeviceThresholdScopeInput>,
) -> Result<Option<DeviceThresholdScope>, Error> {
    let opted_in = wanted
        .permissions
        .contains(&Permission::DeviceThresholdRequest);
    let Some(scope) = scope else {
        return if opted_in {
            Err(invalid("Grant one exact device for device thresholds."))
        } else {
            Ok(None)
        };
    };
    if !cfg!(any(test, feature = "test-support"))
        || !opted_in
        || wanted.scope != Scope::Write
        || wanted.made_for != MadeFor::Agent
    {
        return Err(invalid(
            "Device thresholds require a disposable opted-in agent WRITE key.",
        ));
    }
    let device = scope
        .device_id
        .parse::<Uuid>()
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == scope.device_id.as_str())
        .ok_or_else(|| invalid("Enter an exact device UUID."))?;
    Ok(Some(DeviceThresholdScope {
        device: device.into(),
        expires_at: scope.expires_at,
    }))
}

fn invalid(message: &'static str) -> Error {
    Error::Invalid(vec![FieldError::new(FIELD, message)])
}

impl DeviceThresholdScope {
    pub(super) fn verify_expiry(
        &self,
        (now, key_expires_at): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<(), Error> {
        if self.expires_at <= now || self.expires_at > key_expires_at {
            return Err(invalid(
                "Choose an expiry after now and no later than the key expiry.",
            ));
        }
        Ok(())
    }

    pub(super) async fn insert(
        &self,
        conn: &mut PgConnection,
        (key, owner, profile): (ApiKeyId, OperatorId, Uuid),
    ) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO access.device_threshold_grants
                (credential_id, operator_id, device_id, expires_at, profile_generation)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(key)
        .bind(owner)
        .bind(self.device)
        .bind(self.expires_at)
        .bind(profile)
        .execute(conn)
        .await
        .map_err(Error::Database)?;
        Ok(())
    }
}

/// Locks the current exact grant and API-key row. The caller still checks the clock after waits.
pub(crate) async fn lock_device_threshold_grant(
    conn: &mut PgConnection,
    (credential, owner, device): (TokenId, OperatorId, DeviceId),
) -> Result<Option<LiveGrant>, sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    sqlx::query_as(
        "SELECT least(t.expires_at, g.expires_at) AS expires_at, g.profile_generation
         FROM access.api_tokens AS t JOIN access.device_threshold_grants AS g
           ON g.credential_id = t.id AND g.operator_id = t.operator_id
         WHERE t.id = $1 AND t.operator_id = $2 AND g.device_id = $3
           AND t.kind = 'api_key' AND t.scope = 'write' AND t.made_for = 'agent'
           AND t.permissions @> ARRAY['DEVICE_THRESHOLD_REQUEST']::text[]
           AND t.expires_at IS NOT NULL FOR SHARE OF t, g",
    )
    .bind(credential)
    .bind(owner)
    .bind(device)
    .fetch_optional(conn)
    .await
}

/// Current identity for a direct disposable threshold read or inert preparation. The GraphQL
/// edge checks the actual same origin separately when the credential is a browser session.
pub(crate) async fn lock_threshold_operator_session(
    conn: &mut PgConnection,
    identity: &crate::fleet::access::Identity,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    use crate::fleet::access::TokenKind;

    if !cfg!(any(test, feature = "test-support"))
        || identity.scope() != Scope::Write
        || !matches!(
            identity.kind(),
            TokenKind::Login | TokenKind::Browser | TokenKind::CommandLine
        )
    {
        return Ok(None);
    }
    let Some(owner) = identity.operator() else {
        return Ok(None);
    };
    let credential = identity.hosting_requester();
    if identity.kind() == TokenKind::CommandLine {
        if !identity.linked_command_line() {
            return Ok(None);
        }
        return lock_linked_deadline(conn, (credential, owner.id)).await;
    }
    sqlx::query_scalar(
        "SELECT least(expires_at, last_used_at + idle_seconds * interval '1 second') AS deadline
         FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND scope = 'write'
           AND kind IN ('login', 'browser') AND expires_at IS NOT NULL
           AND (idle_seconds IS NULL OR last_used_at IS NOT NULL)
         FOR SHARE",
    )
    .bind(credential)
    .bind(owner.id)
    .fetch_optional(conn)
    .await
}

/// Match the exact current parent before locking the child, as link and revocation do.
pub(super) async fn lock_linked_deadline(
    conn: &mut PgConnection,
    (child, owner): (TokenId, OperatorId),
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    let parent: Option<TokenId> = sqlx::query_scalar(
        "SELECT parent_id FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND kind = 'command_line'
           AND parent_id IS NOT NULL",
    )
    .bind(child)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(parent) = parent else {
        return Ok(None);
    };
    let parent_deadline: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT least(expires_at, last_used_at + idle_seconds * interval '1 second')
         FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND scope = 'write'
           AND kind IN ('login', 'browser') AND expires_at IS NOT NULL
           AND (idle_seconds IS NULL OR last_used_at IS NOT NULL)
         FOR SHARE",
    )
    .bind(parent)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(parent_deadline) = parent_deadline else {
        return Ok(None);
    };
    let child_deadline: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT least(expires_at, last_used_at + idle_seconds * interval '1 second')
         FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND parent_id = $3
           AND kind = 'command_line' AND scope = 'write' AND expires_at IS NOT NULL
           AND (idle_seconds IS NULL OR last_used_at IS NOT NULL)
         FOR SHARE",
    )
    .bind(child)
    .bind(owner)
    .bind(parent)
    .fetch_optional(conn)
    .await?;
    Ok(child_deadline.map(|deadline| deadline.min(parent_deadline)))
}
