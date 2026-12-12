//! One immutable exact device grant for an opted-in disposable Agent WRITE key.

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
        (key, owner): (ApiKeyId, OperatorId),
    ) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO access.device_threshold_grants (credential_id, operator_id, device_id, expires_at)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(key)
        .bind(owner)
        .bind(self.device)
        .bind(self.expires_at)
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
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    sqlx::query_scalar(
        "SELECT least(t.expires_at, g.expires_at)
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
    sqlx::query_scalar(
        "SELECT least(expires_at, last_used_at + idle_seconds * interval '1 second') AS deadline
         FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND scope = 'write'
           AND kind IN ('login', 'browser', 'command_line')
           AND (idle_seconds IS NULL OR last_used_at IS NOT NULL)
           AND (expires_at IS NOT NULL OR idle_seconds IS NOT NULL)
         FOR SHARE",
    )
    .bind(identity.hosting_requester())
    .bind(owner.id)
    .fetch_optional(conn)
    .await
}
