//! Reauthorize the requesting credential rather than substituting the reviewer.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{lock_device_threshold_grant, lock_linked_deadline};
use crate::ids::{DeviceId, OperatorId, TokenId};

pub(crate) struct ThresholdRequestOrigin {
    pub(crate) expires_at: DateTime<Utc>,
    // The linked CLI uses existing operator authority, without a derived Agent grant.
    pub(crate) grant_profile: Option<Uuid>,
}

pub(crate) async fn lock_threshold_request_origin(
    conn: &mut PgConnection,
    scope: (TokenId, OperatorId, DeviceId),
) -> Result<Option<ThresholdRequestOrigin>, sqlx::Error> {
    let (credential, owner, _) = scope;
    let kind: Option<String> = sqlx::query_scalar(
        "SELECT kind FROM access.api_tokens
         WHERE id = $1 AND operator_id = $2 AND scope = 'write'
           AND kind IN ('api_key', 'command_line')",
    )
    .bind(credential)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?;
    match kind.as_deref() {
        Some("api_key") => Ok(lock_device_threshold_grant(conn, scope)
            .await?
            .map(|grant| ThresholdRequestOrigin {
                expires_at: grant.expires_at,
                grant_profile: Some(grant.profile_generation),
            })),
        Some("command_line") => {
            Ok(lock_linked_deadline(conn, (credential, owner))
                .await?
                .map(|expires_at| ThresholdRequestOrigin {
                    expires_at,
                    grant_profile: None,
                }))
        }
        _ => Ok(None),
    }
}
