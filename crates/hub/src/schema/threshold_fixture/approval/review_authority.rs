//! Prove the two independent principals and exact current disposable profile under lock.

use std::sync::Arc;

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::super::authority;
use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    config::Config,
    fleet::{
        access::{
            Identity, SameOrigin, TokenKind, device_threshold::lock_threshold_request_origin,
            lock_factor_account, lock_hosting_browser,
        },
        checks::thresholds::requests::{self, Request},
        metrics::{FixtureProfile, lock_fixture_profile},
    },
};

pub(super) struct Session {
    pub(super) expires_at: DateTime<Utc>,
    pub(super) profile: FixtureProfile,
    pub(super) request: Request,
}

pub(super) fn config<'a>(ctx: &Context<'a>) -> Result<&'a Config> {
    Ok(schema_dependency::<Arc<Config>>(ctx)?.as_ref())
}

pub(super) fn reviewer<'a>(ctx: &Context<'a>) -> Result<&'a Identity> {
    if !cfg!(any(test, feature = "test-support")) || config(ctx)?.hosted_cloud_key_file.is_some() {
        return Err(authority::unavailable());
    }
    ctx.data_opt::<Identity>()
        .filter(|identity| {
            identity.kind() == TokenKind::Browser && ctx.data_opt::<SameOrigin>().is_some()
        })
        .ok_or_else(|| {
            coded(
                "Review this request in a separately signed-in Hub browser.",
                ErrorCode::Forbidden,
            )
        })
}

pub(super) async fn lock(
    conn: &mut PgConnection,
    reviewer: &Identity,
    request: Uuid,
) -> Result<Session> {
    let operator = reviewer.operator().ok_or_else(authority::unavailable)?.id;
    // This first read discloses no data. The row is read again under the request lock below.
    let target = requests::owned_target(conn, (request, operator))
        .await
        .map_err(internal)?
        .filter(|target| target.credential != reviewer.hosting_requester())
        .ok_or_else(authority::unavailable)?;
    if !lock_factor_account(conn, operator)
        .await
        .map_err(internal)?
    {
        return Err(authority::unavailable());
    }
    let origin = lock_threshold_request_origin(conn, (target.credential, operator, target.device))
        .await
        .map_err(internal)?
        .ok_or_else(authority::unavailable)?;
    let browser = lock_hosting_browser(conn, reviewer)
        .await
        .map_err(internal)?
        .ok_or_else(authority::unavailable)?;
    let profile = lock_fixture_profile(conn, target.device)
        .await
        .map_err(internal)?
        .filter(|profile| {
            origin
                .grant_profile
                .is_none_or(|grant| grant == profile.generation)
        })
        .ok_or_else(authority::unavailable)?;
    let request = requests::lock_reviewed(conn, (request, operator), &target)
        .await
        .map_err(internal)?
        .filter(|request| request.source_profile == profile.generation)
        .ok_or_else(authority::unavailable)?;
    Ok(Session {
        expires_at: origin.expires_at.min(browser).min(profile.token_expires),
        profile,
        request,
    })
}

impl Session {
    pub(super) fn confirm(&self, now: DateTime<Utc>) -> Result<()> {
        if now >= self.expires_at {
            return Err(authority::unavailable());
        }
        Ok(())
    }
}
