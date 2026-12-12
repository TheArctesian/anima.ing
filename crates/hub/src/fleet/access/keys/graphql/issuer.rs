//! Serializes issuance with the actual signed-in issuer and bounds linked scopes.

use std::sync::Arc;

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};

use crate::{
    api_errors::{FieldError, internal, invalid, schema_dependency},
    clock::Clock,
    fleet::access::{Error as AccessError, Permission, TokenKind, lock_factor_account},
    ids::{OperatorId, TokenId},
};

use super::{
    configuration, device_threshold,
    device_threshold::{ThresholdProfileAdmission, ThresholdProfileBinding},
    history, to_graphql,
};

pub(super) fn require_permission_issuer(kind: TokenKind, permissions: &[Permission]) -> Result<()> {
    if permissions.iter().any(|permission| {
        matches!(
            permission,
            Permission::DeviceLease
                | Permission::HostingRequest
                | Permission::HostingRouteRequest
                | Permission::HostingDomainRequest
                | Permission::HostingRouteRemovalRequest
                | Permission::ApplicationHistory
                | Permission::CatalogueOverrideRequest
                | Permission::ApplicationConfiguration
                | Permission::DeviceThresholdRequest
        )
    }) && !matches!(kind, TokenKind::Login | TokenKind::Browser)
    {
        return Err(AccessError::KindRefused.into_graphql());
    }
    Ok(())
}

pub(super) async fn threshold_issuer(
    conn: &mut sqlx::PgConnection,
    issuer: (TokenId, OperatorId),
    (threshold, already_locked): (
        Option<&device_threshold::DeviceThresholdScope>,
        Option<DateTime<Utc>>,
    ),
    clock: &dyn Clock,
) -> Result<Option<DateTime<Utc>>> {
    if threshold.is_none() || already_locked.is_some() {
        return Ok(already_locked);
    }
    if !lock_factor_account(conn, issuer.1)
        .await
        .map_err(internal)?
    {
        return Err(AccessError::Unauthenticated.into_graphql());
    }
    history::lock_issuer_for(conn, issuer, clock, device_threshold::FIELD)
        .await
        .map_err(to_graphql)
}

pub(super) async fn threshold_profile(
    ctx: &Context<'_>,
    conn: &mut sqlx::PgConnection,
    scope: Option<&device_threshold::DeviceThresholdScope>,
) -> Result<Option<ThresholdProfileBinding>> {
    let Some(scope) = scope else {
        return Ok(None);
    };
    let admission = schema_dependency::<Arc<dyn ThresholdProfileAdmission>>(ctx)?;
    let profile = admission
        .lock_current_profile(conn, scope.device)
        .await
        .map_err(internal)?;
    profile.map(Some).ok_or_else(|| {
        invalid(&[FieldError::new(
            device_threshold::FIELD,
            "Choose a device with a current approved disposable profile.",
        )])
    })
}

type CheckedScopes<'a> = (
    &'a [history::ApplicationHistoryScope],
    &'a [history::ApplicationHistoryScope],
);

pub(super) async fn scoped_issuer(
    conn: &mut sqlx::PgConnection,
    issuer: (TokenId, OperatorId),
    (history, cfg): CheckedScopes<'_>,
    clock: &dyn Clock,
) -> Result<Option<DateTime<Utc>>> {
    if history.is_empty() && cfg.is_empty() {
        return Ok(None);
    }
    if !lock_factor_account(conn, issuer.1)
        .await
        .map_err(internal)?
    {
        return Err(AccessError::Unauthenticated.into_graphql());
    }
    if cfg.is_empty() {
        history::lock_issuer(conn, issuer, clock)
            .await
            .map_err(to_graphql)?;
        Ok(None)
    } else {
        history::lock_issuer_for(conn, issuer, clock, configuration::FIELD)
            .await
            .map_err(to_graphql)
    }
}

pub(super) async fn validate_scope_deadlines(
    conn: &mut sqlx::PgConnection,
    issuer: (TokenId, OperatorId),
    (history, cfg): CheckedScopes<'_>,
    (clock, expiry): (&dyn Clock, DateTime<Utc>),
) -> Result<()> {
    if !history.is_empty() {
        history::lock_issuer(conn, issuer, clock)
            .await
            .map_err(to_graphql)?;
        history::check_deadlines(history, expiry, clock.now()).map_err(to_graphql)?;
    }
    if !cfg.is_empty() {
        let until = history::lock_issuer_for(conn, issuer, clock, configuration::FIELD)
            .await
            .map_err(to_graphql)?;
        configuration::check_deadlines(cfg, expiry.min(until.unwrap_or(expiry)), clock.now())
            .map_err(to_graphql)?;
    }
    Ok(())
}

pub(super) fn validate_threshold_deadline(
    grant: Option<(
        device_threshold::DeviceThresholdScope,
        ThresholdProfileBinding,
    )>,
    clock: &dyn Clock,
    key_expiry: DateTime<Utc>,
    issuer_expiry: Option<DateTime<Utc>>,
) -> Result<()> {
    if let Some((grant, binding)) = grant {
        let deadline = key_expiry
            .min(issuer_expiry.unwrap_or(key_expiry))
            .min(binding.expires_at);
        grant
            .verify_expiry((clock.now(), deadline))
            .map_err(to_graphql)?;
    }
    Ok(())
}
