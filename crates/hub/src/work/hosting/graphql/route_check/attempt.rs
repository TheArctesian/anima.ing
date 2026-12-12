//! Acquire a fresh operator-authorized attempt, observe DNS without a transaction,
//! and fence and commit the single observation with its receipt.

mod run;

use async_graphql::{Context, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgConnection;
use tokio::time::Instant;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::{
        access::{Identity, Recheck, fresh_hosting_totp},
        credentials::{Secret, Vault},
        devices,
        events::{self, AuditAction, AuditTarget, Bus, ClientAddr, NewAudit},
    },
    work::routes::{self, Route, graphql::settings, proof::Read, scoped_dns::Check},
};

use super::{
    Blocker, HostingRouteCheckApprovalInput, HostingRouteCheckRequest, Request, Requester, browser,
    browser_expires, clock, config, credential_expires, device_error, fingerprint, lock_account,
    operator, reviewer, route_error, store, unavailable, view::HostingRouteCheckReceipt,
};

const ATTEMPT_LIMIT: TimeDelta = TimeDelta::seconds(10);

struct Locked {
    request: Request,
    route: Route,
    device_revision: DateTime<Utc>,
    now: DateTime<Utc>,
    access_deadline: DateTime<Utc>,
}

struct Attempt {
    id: Uuid,
    deadline: DateTime<Utc>,
    wall_deadline: Instant,
    dns: Check,
}

pub(super) async fn approve(
    ctx: &Context<'_>,
    input: HostingRouteCheckApprovalInput,
) -> Result<HostingRouteCheckRequest> {
    let identity = reviewer(ctx, "approveHostingRouteCheck")?;
    routes::routing_here(cfg!(unix)).map_err(routes::graphql::to_graphql)?;
    if !browser::self_hosted(ctx)? {
        return Err(coded(
            "Hosted approval is unavailable.",
            ErrorCode::Forbidden,
        ));
    }
    let id = input.id.parse::<Uuid>().map_err(|_| unavailable())?;
    let database = pool(ctx)?;
    let mut tx = database.begin().await.map_err(internal)?;
    let locked = lock(ctx, &mut tx, identity, id).await?;
    if locked.request.revision != input.revision {
        return Err(changed());
    }
    if locked.request.attempt_id.is_some() {
        tx.commit().await.map_err(internal)?;
        return Ok(HostingRouteCheckRequest::new(
            locked.request,
            locked.now,
            Blocker::OperatorApprovalRequired,
        ));
    }
    if locked.request.expires_at <= locked.now {
        return Err(coded("This route check expired.", ErrorCode::Conflict));
    }
    let dns = authorized_dns(ctx, &locked)?;

    let code = Secret::from(input.totp_code);
    let code = std::str::from_utf8(code.expose()).map_err(internal)?;
    let vault = schema_dependency::<Vault>(ctx)?;
    let bus = schema_dependency::<Bus>(ctx)?;
    let verified = fresh_hosting_totp(&mut tx, (vault, bus), identity, (code, locked.now))
        .await
        .map_err(internal)?;
    if verified != Recheck::Passed {
        tx.commit().await.map_err(internal)?;
        return Err(browser::factor_refusal(verified));
    }
    let deadline = attempt_deadline(ctx, &locked)?;
    let attempt = Attempt {
        id: Uuid::now_v7(),
        deadline,
        wall_deadline: Instant::now() + ATTEMPT_LIMIT.to_std().unwrap_or_default(),
        dns,
    };
    store::attempt(
        &mut tx,
        id,
        (attempt.id, identity.hosting_requester(), deadline),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    run::execute(ctx, identity, &locked, attempt).await
}

fn attempt_deadline(ctx: &Context<'_>, locked: &Locked) -> Result<DateTime<Utc>> {
    let deadline = locked
        .access_deadline
        .min(locked.request.expires_at)
        .min(locked.now + ATTEMPT_LIMIT);
    if clock(ctx)?.now() >= deadline {
        return Err(changed());
    }
    Ok(deadline)
}

fn authorized_dns(ctx: &Context<'_>, locked: &Locked) -> Result<Check> {
    let settings = settings(ctx)?;
    let dns = Check::allowed(config(ctx)?, &settings, &locked.route.name).ok_or_else(|| {
        coded(
            "The public DNS check policy is unavailable.",
            ErrorCode::Unavailable,
        )
    })?;
    let digest = fingerprint(
        ctx,
        &settings,
        (&locked.route, locked.device_revision),
        Some(&dns),
    )?;
    if locked.request.fingerprint != digest {
        return Err(changed());
    }
    Ok(dns)
}

async fn lock(
    ctx: &Context<'_>,
    tx: &mut PgConnection,
    identity: &Identity,
    id: Uuid,
) -> Result<Locked> {
    let owner = operator(identity)?;
    lock_account(tx, owner).await?;
    let target = store::target(tx, (owner, id))
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)?;
    let who = Requester {
        operator: owner,
        credential: target.credential,
    };
    let origin = credential_expires(tx, who).await?;
    let reviewer = browser_expires(tx, identity).await?;
    let device_revision = devices::lock_hosting_revision(tx, target.device)
        .await
        .map_err(device_error)?;
    let route = routes::lock_route(tx, target.route)
        .await
        .map_err(route_error)?;
    let clock = clock(ctx)?;
    let request = store::read(tx, who, id, clock.now())
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)?;
    let access_deadline = origin.map_or(reviewer, |expires| expires.min(reviewer));
    let now = clock.now();
    if access_deadline <= now {
        return Err(unavailable());
    }
    Ok(Locked {
        request,
        route,
        device_revision,
        now,
        access_deadline,
    })
}

async fn current(
    ctx: &Context<'_>,
    identity: &Identity,
    id: Uuid,
) -> Result<HostingRouteCheckRequest> {
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let locked = lock(ctx, &mut tx, identity, id).await?;
    tx.commit().await.map_err(internal)?;
    Ok(HostingRouteCheckRequest::new(
        locked.request,
        locked.now,
        Blocker::OperatorApprovalRequired,
    ))
}

async fn complete(
    ctx: &Context<'_>,
    identity: &Identity,
    (id, attempt): (Uuid, Uuid),
    observation: Read,
) -> Result<HostingRouteCheckRequest> {
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let locked = lock(ctx, &mut tx, identity, id).await?;
    let deadline = locked
        .request
        .attempt_deadline
        .ok_or_else(unavailable)?
        .min(locked.access_deadline);
    if locked.request.attempt_id != Some(attempt)
        || locked.request.reviewer_id != Some(identity.hosting_requester())
        || locked.request.terminal_at.is_some()
        || locked.now >= deadline
    {
        tx.commit().await.map_err(internal)?;
        return Ok(HostingRouteCheckRequest::new(
            locked.request,
            locked.now,
            Blocker::OperatorApprovalRequired,
        ));
    }

    let checked = keep_observation(ctx, &mut tx, &locked, observation).await?;
    let receipt = checked
        .as_ref()
        .map(|route| HostingRouteCheckReceipt::new(route, locked.now, observation));
    let change = json!({
        "routeCheckId": id, "routeId": locked.route.id, "revision": locked.request.revision,
        "checked": checked.is_some(), "proof": checked.as_ref().map(|route| route.proof.as_str()),
    });
    store::finish(&mut tx, (id, attempt), locked.now, receipt)
        .await
        .map_err(internal)?;
    events::audit(
        &mut tx,
        locked.now,
        NewAudit {
            operator: identity.operator().ok_or_else(unavailable)?.clone(),
            action: AuditAction::Update,
            target: AuditTarget::Device(locked.route.device),
            client: *schema_dependency::<ClientAddr>(ctx)?,
            change,
        },
    )
    .await
    .map_err(internal)?;
    if clock(ctx)?.now() >= deadline {
        return Err(changed());
    }
    tx.commit().await.map_err(internal)?;
    current(ctx, identity, id).await
}

async fn keep_observation(
    ctx: &Context<'_>,
    tx: &mut PgConnection,
    locked: &Locked,
    observation: Read,
) -> Result<Option<Route>> {
    let settings = settings(ctx)?;
    let dns = Check::allowed(config(ctx)?, &settings, &locked.route.name);
    let digest = fingerprint(
        ctx,
        &settings,
        (&locked.route, locked.device_revision),
        dns.as_ref(),
    )?;
    if dns.is_some() && locked.request.fingerprint == digest {
        Ok(Some(
            routes::keep_proof(tx, &locked.route, observation, locked.now)
                .await
                .map_err(route_error)?,
        ))
    } else {
        Ok(None)
    }
}

fn changed() -> async_graphql::Error {
    coded(
        "The route check changed or expired. Review the current route before preparing another.",
        ErrorCode::Conflict,
    )
}
