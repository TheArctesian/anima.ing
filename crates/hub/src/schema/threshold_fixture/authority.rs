//! Resolve the exact credential and current fixture profile before reading or preparing.

use std::sync::Arc;

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    clock::Clock,
    fleet::{
        access::{
            Identity, Permission, SameOrigin, TokenKind,
            device_threshold::{lock_device_threshold_grant, lock_threshold_operator_session},
        },
        metrics::{FixtureProfile, lock_fixture_profile},
    },
    ids::DeviceId,
};

pub(super) struct BoundScope {
    pub(super) device: DeviceId,
    pub(super) credential_expiry: DateTime<Utc>,
    pub(super) profile: FixtureProfile,
}

pub(super) fn clock<'a>(ctx: &Context<'a>) -> Result<&'a Arc<dyn Clock>> {
    schema_dependency::<Arc<dyn Clock>>(ctx)
}

pub(super) fn unavailable() -> async_graphql::Error {
    coded("That threshold scope is unavailable.", ErrorCode::NotFound)
}

pub(super) async fn lock(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<BoundScope> {
    if !cfg!(any(test, feature = "test-support")) {
        return Err(unavailable());
    }
    let identity = ctx
        .data_opt::<Identity>()
        .ok_or_else(|| coded("Sign in to this Hub.", ErrorCode::Unauthenticated))?;
    let operator = identity.operator().ok_or_else(unavailable)?.id;
    let credential = identity.hosting_requester();
    let (expiry, grant_profile) = if identity.kind() == TokenKind::ApiKey {
        if !identity
            .permissions()
            .contains(&Permission::DeviceThresholdRequest)
        {
            return Err(coded(
                "This key has no device threshold grant.",
                ErrorCode::Forbidden,
            ));
        }
        let grant = lock_device_threshold_grant(conn, (credential, operator, device))
            .await
            .map_err(internal)?
            .ok_or_else(unavailable)?;
        (grant.expires_at, Some(grant.profile_generation))
    } else {
        if identity.kind() == TokenKind::Browser && ctx.data_opt::<SameOrigin>().is_none() {
            return Err(coded(
                "Open device thresholds in this Hub's browser page.",
                ErrorCode::Forbidden,
            ));
        }
        let expires = lock_threshold_operator_session(conn, identity)
            .await
            .map_err(internal)?
            .ok_or_else(unavailable)?;
        (expires, None)
    };
    if expiry <= clock(ctx)?.now() {
        return Err(unavailable());
    }
    let profile = lock_fixture_profile(conn, device)
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)?;
    if grant_profile.is_some_and(|expected| expected != profile.generation) {
        return Err(unavailable());
    }
    Ok(BoundScope {
        device,
        credential_expiry: expiry,
        profile,
    })
}

impl BoundScope {
    pub(super) fn confirm(&self, now: DateTime<Utc>) -> Result<()> {
        if now >= self.credential_expiry || now >= self.profile.token_expires {
            return Err(unavailable());
        }
        Ok(())
    }
}
