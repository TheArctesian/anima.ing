//! H111: prepare, review and follow one attempt to observe an exact route's DNS proof.

mod attempt;
mod store;
mod view;

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result};
use chrono::{DateTime, Utc};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    config::Config,
    fleet::{
        access::{
            Authenticated, Identity, Permission, SameOrigin, Scope, TokenKind, lock_factor_account,
            lock_hosting_browser, operator_only,
        },
        devices,
    },
    ids::{DeviceId, OperatorId, RouteId, TokenId},
    work::routes::{self, Route, Settings, graphql::settings, scoped_dns::Check},
};

use self::{
    store::{Request, Requester},
    view::{HostingRouteCheckBlocker as Blocker, HostingRouteCheckRequest, Intent},
};
use super::super::approval as browser;

/// Fixture observer compiled only for disposable Hub tests.
#[cfg(feature = "test-support")]
pub struct TestDns(
    pub  Arc<
        dyn Fn(String) -> futures_util::future::BoxFuture<'static, routes::proof::Read>
            + Send
            + Sync,
    >,
);

#[derive(Default)]
pub struct Query;

#[Object(name = "HostingRouteCheckQuery")]
impl Query {
    /// Read the exact route check prepared by the current credential.
    #[graphql(guard = "Authenticated")]
    async fn hosting_route_check_request(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteCheckRequest>> {
        let who = requester(ctx, "hostingRouteCheckRequest")?;
        read(ctx, &id, (who.operator, Reader::Requester(who.credential))).await
    }

    /// Review this operator's request through a separate same-origin browser session.
    #[graphql(guard = "Authenticated")]
    async fn hosting_route_check_review(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteCheckRequest>> {
        let identity = reviewer(ctx, "hostingRouteCheckReview")?;
        read(ctx, &id, (operator(identity)?, Reader::Reviewer(identity))).await
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HostingRouteCheckMutation")]
impl Mutation {
    /// Prepare an exact request without resolving DNS or changing proof.
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_route_check(
        &self,
        ctx: &Context<'_>,
        route_id: ID,
    ) -> Result<HostingRouteCheckRequest> {
        prepare(ctx, route_id.parse().map_err(|_| unavailable())?).await
    }

    /// Approve one bounded check or return the existing result.
    #[graphql(guard = "Authenticated")]
    async fn approve_hosting_route_check(
        &self,
        ctx: &Context<'_>,
        input: HostingRouteCheckApprovalInput,
    ) -> Result<HostingRouteCheckRequest> {
        attempt::approve(ctx, input).await
    }
}

#[derive(InputObject)]
struct HostingRouteCheckApprovalInput {
    id: ID,
    revision: i32,
    totp_code: String,
}

async fn prepare(ctx: &Context<'_>, id: RouteId) -> Result<HostingRouteCheckRequest> {
    let who = requester(ctx, "prepareHostingRouteCheck")?;
    let db = pool(ctx)?;
    let before = routes::get(db, id).await.map_err(route_error)?;
    let mut tx = db.begin().await.map_err(internal)?;
    lock_account(&mut tx, who.operator).await?;
    let credential = credential_expires(&mut tx, who).await?;
    let device_revision = devices::lock_hosting_revision(&mut tx, before.device)
        .await
        .map_err(device_error)?;
    let route = routes::lock_route(&mut tx, id).await.map_err(route_error)?;
    let now = clock(ctx)?.now();
    if credential.is_some_and(|at| at <= now) || route.device != before.device {
        return Err(unavailable());
    }
    let settings = settings(ctx)?;
    let dns = Check::allowed(config(ctx)?, &settings, &route.name);
    let digest = fingerprint(ctx, &settings, (&route, device_revision), dns.as_ref())?;
    let request = store::prepare(
        &mut tx,
        who,
        (Intent::new(&route, &settings.proof), digest),
        now,
    )
    .await
    .map_err(internal)?
    .ok_or_else(|| coded("Too many pending route checks.", ErrorCode::Conflict))?;
    tx.commit().await.map_err(internal)?;
    let blocker = pending_blocker(ctx, dns.as_ref())?;
    Ok(HostingRouteCheckRequest::new(request, now, blocker))
}

enum Reader<'a> {
    Requester(TokenId),
    Reviewer(&'a Identity),
}

async fn read(
    ctx: &Context<'_>,
    id: &ID,
    (owner, reader): (OperatorId, Reader<'_>),
) -> Result<Option<HostingRouteCheckRequest>> {
    let Ok(id) = id.parse::<Uuid>() else {
        return Ok(None);
    };
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    lock_account(&mut tx, owner).await?;
    let Some(target) = store::target(&mut tx, (owner, id))
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let who = Requester {
        operator: owner,
        credential: target.credential,
    };
    if matches!(reader, Reader::Requester(credential) if credential != who.credential) {
        return Ok(None);
    }

    let Some(origin) = store::credential(&mut tx, who).await.map_err(internal)? else {
        return Ok(None);
    };
    let reviewer_expiry = if let Reader::Reviewer(identity) = reader {
        let Some(expires) = store::reviewing(&mut tx, (owner, identity.hosting_requester()))
            .await
            .map_err(internal)?
        else {
            return Ok(None);
        };
        Some(expires)
    } else {
        None
    };
    let device_revision = match devices::lock_hosting_revision(&mut tx, target.device).await {
        Ok(revision) => revision,
        Err(devices::Error::NotFound(_)) => return Ok(None),
        Err(error) => return Err(internal(error)),
    };
    let route = match routes::lock_route(&mut tx, target.route).await {
        Ok(route) => route,
        Err(routes::Error::NotFound) => return Ok(None),
        Err(error) => return Err(internal(error)),
    };
    let now = clock(ctx)?.now();
    if expiry(origin, reviewer_expiry).is_some_and(|at| at <= now) {
        return Ok(None);
    }
    let Some(request) = store::read(&mut tx, who, id, now).await.map_err(internal)? else {
        return Ok(None);
    };
    let pending = review_blocker(ctx, (&route, device_revision), (&request, target.device))?;
    tx.commit().await.map_err(internal)?;
    Ok(Some(HostingRouteCheckRequest::new(request, now, pending)))
}

fn review_blocker(
    ctx: &Context<'_>,
    (route, device_revision): (&Route, DateTime<Utc>),
    (request, device): (&Request, DeviceId),
) -> Result<Blocker> {
    let settings = settings(ctx)?;
    let dns = Check::allowed(config(ctx)?, &settings, &route.name);
    let digest = fingerprint(ctx, &settings, (route, device_revision), dns.as_ref())?;
    if route.device != device || request.fingerprint != digest {
        Ok(Blocker::ReviewStale)
    } else {
        pending_blocker(ctx, dns.as_ref())
    }
}

fn requester(ctx: &Context<'_>, root: &str) -> Result<Requester> {
    let identity = operator_only(ctx, root)?;
    let allowed = match identity.kind() {
        TokenKind::ApiKey => identity
            .permissions()
            .contains(&Permission::HostingRouteRequest),
        TokenKind::Login | TokenKind::CommandLine => true,
        _ => false,
    };
    if identity.scope() != Scope::Write || !allowed {
        return Err(unavailable());
    }
    Ok(Requester {
        operator: operator(identity)?,
        credential: identity.hosting_requester(),
    })
}

fn reviewer<'a>(ctx: &Context<'a>, root: &str) -> Result<&'a Identity> {
    let identity = browser::reviewer(ctx, root)?;
    if ctx.data_opt::<SameOrigin>().is_none() {
        return Err(unavailable());
    }
    Ok(identity)
}

fn operator(identity: &Identity) -> Result<OperatorId> {
    Ok(identity.operator().ok_or_else(unavailable)?.id)
}

async fn lock_account(conn: &mut PgConnection, owner: OperatorId) -> Result<()> {
    if !lock_factor_account(conn, owner).await.map_err(internal)? {
        return Err(unavailable());
    }
    Ok(())
}

async fn credential_expires(
    conn: &mut PgConnection,
    who: Requester,
) -> Result<Option<DateTime<Utc>>> {
    store::credential(conn, who)
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)
}

async fn browser_expires(conn: &mut PgConnection, identity: &Identity) -> Result<DateTime<Utc>> {
    lock_hosting_browser(conn, identity)
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)
}

fn expiry(origin: Option<DateTime<Utc>>, reviewer: Option<DateTime<Utc>>) -> Option<DateTime<Utc>> {
    origin.into_iter().chain(reviewer).min()
}

fn fingerprint(
    ctx: &Context<'_>,
    settings: &Settings,
    (route, device_revision): (&Route, DateTime<Utc>),
    dns: Option<&Check>,
) -> Result<[u8; 32]> {
    let rule = match &settings.proof {
        routes::proof::ProofRule::Token { hub } => json!({ "txt": hub }),
        routes::proof::ProofRule::Address(address) => json!({ "address": address }),
    };
    let policy = dns.map(|dns| (dns.namespace.as_str(), dns.resolver));
    let binding = json!([
        "anima/hosting/route-check/v1",
        config(ctx)?.public_origin,
        settings.names.hub,
        settings.names.cookie_domains,
        policy,
        rule,
        Intent::new(route, &settings.proof),
        route.created_at,
        route.proof_generation,
        route.redirect_to,
        route.address,
        route.token,
        device_revision,
    ]);
    Ok(Sha256::digest(serde_json::to_vec(&binding).map_err(internal)?).into())
}

fn pending_blocker(ctx: &Context<'_>, dns: Option<&Check>) -> Result<Blocker> {
    Ok(if !browser::self_hosted(ctx)? {
        Blocker::HostedApprovalUnavailable
    } else if dns.is_none() {
        Blocker::DnsPolicyUnavailable
    } else {
        Blocker::OperatorApprovalRequired
    })
}

fn clock<'a>(ctx: &Context<'a>) -> Result<&'a dyn Clock> {
    Ok(schema_dependency::<Arc<dyn Clock>>(ctx)?.as_ref())
}

fn config<'a>(ctx: &Context<'a>) -> Result<&'a Config> {
    Ok(schema_dependency::<Arc<Config>>(ctx)?.as_ref())
}

fn route_error(error: routes::Error) -> async_graphql::Error {
    match error {
        routes::Error::NotFound => unavailable(),
        other => internal(other),
    }
}

fn device_error(error: devices::Error) -> async_graphql::Error {
    match error {
        devices::Error::NotFound(_) => unavailable(),
        other => internal(other),
    }
}

fn unavailable() -> async_graphql::Error {
    coded("That route check is unavailable.", ErrorCode::NotFound)
}
