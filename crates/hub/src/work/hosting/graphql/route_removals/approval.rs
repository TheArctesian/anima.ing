//! One fenced local delete, scoped receipt, and audit for an exact H113 browser approval.

use std::time::Duration;

use async_graphql::{Context, Result};
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::{
        access::{
            Identity, Recheck, fresh_hosting_totp, lock_factor_account, lock_hosting_browser,
        },
        credentials::{Secret, Vault},
        events::{self, AuditAction, AuditTarget, Bus, ClientAddr, NewAudit},
    },
    ids::OperatorId,
    work::routes::{
        self,
        graphql::{to_graphql, trail},
    },
};

use super::{
    HostingRouteRemovalApproval, HostingRouteRemovalRequest, browser, clock, digest, parse,
    request_view, reviewer, snapshot, store, unavailable, view,
};

const APPROVAL_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) async fn approve(
    ctx: &Context<'_>,
    input: HostingRouteRemovalApproval,
) -> Result<HostingRouteRemovalRequest> {
    let reviewer = reviewer(ctx, "approveHostingRouteRemoval")?;
    if !browser::self_hosted(ctx)? {
        return Err(coded(
            "Hosted route removal approvals are unavailable.",
            ErrorCode::Forbidden,
        ));
    }
    let id = parse(&input.id, "id")?;
    let submitted = digest::decode(&input.review_digest).ok_or_else(changed)?;
    let code = Secret::from(input.totp_code);
    let clock = clock(ctx)?;
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let (request, session_expires) = lock(&mut tx, reviewer, id).await?;
    let now = clock.now();
    if session_expires <= now || !store::retained(&request, now) {
        return Err(unavailable());
    }
    if request.revision != input.revision {
        return Err(changed());
    }
    if let Some(accepted) = &request.approved_digest {
        if !digest::matches(accepted, &submitted) {
            return Err(changed());
        }
        let checked = clock.now();
        if checked >= session_expires || !store::retained(&request, checked) {
            return Err(unavailable());
        }
        tx.commit().await.map_err(internal)?;
        return Ok(request_view(&request, now, true));
    }
    if request.expires_at <= now {
        return Err(expired());
    }

    let verified = verify_factor(ctx, &mut tx, reviewer, (&code, now)).await?;
    if verified != Recheck::Passed {
        tx.commit().await.map_err(internal)?;
        return Err(browser::factor_refusal(verified));
    }

    let deadline = request
        .expires_at
        .min(session_expires)
        .min(now + TimeDelta::seconds(30));
    let saved = tokio::time::timeout(
        APPROVAL_TIMEOUT,
        remove(ctx, &mut tx, reviewer, (&request, &submitted, deadline)),
    )
    .await
    .map_err(|_| expired())??;
    if clock.now() >= deadline {
        return Err(expired());
    }
    tx.commit().await.map_err(internal)?;
    Ok(request_view(&saved, clock.now(), true))
}

async fn verify_factor(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    reviewer: &Identity,
    (code, now): (&Secret, DateTime<Utc>),
) -> Result<Recheck> {
    fresh_hosting_totp(
        conn,
        (
            schema_dependency::<Vault>(ctx)?,
            schema_dependency::<Bus>(ctx)?,
        ),
        reviewer,
        (std::str::from_utf8(code.expose()).map_err(internal)?, now),
    )
    .await
    .map_err(internal)
}

async fn lock(
    conn: &mut PgConnection,
    reviewer: &Identity,
    id: Uuid,
) -> Result<(store::Request, DateTime<Utc>)> {
    let owner = reviewer.operator().ok_or_else(unavailable)?.id;
    if !lock_factor_account(conn, owner).await.map_err(internal)? {
        return Err(unavailable());
    }
    let (request, requester_expires) = store::lock_review(conn, owner, id)
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)?;
    let browser_expires = lock_hosting_browser(conn, reviewer)
        .await
        .map_err(internal)?
        .ok_or_else(|| browser::factor_refusal(Recheck::SignedOut))?;
    Ok((
        request,
        browser_expires.min(requester_expires.unwrap_or(browser_expires)),
    ))
}

async fn remove(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    reviewer: &Identity,
    (request, submitted, deadline): (&store::Request, &[u8; 32], DateTime<Utc>),
) -> Result<store::Request> {
    let operator = reviewer.operator().ok_or_else(unavailable)?;
    let route = locked_target(ctx, conn, operator.id, (request, submitted)).await?;
    let now = clock(ctx)?.now();
    if now >= deadline {
        return Err(expired());
    }
    routes::remove(conn, request.route_id)
        .await
        .map_err(to_graphql)?;
    let saved = store::removed(
        conn,
        request.id,
        (reviewer.hosting_requester(), submitted, now),
    )
    .await
    .map_err(internal)?;
    // The audit is durable with the receipt. The ordinary event writer broadcasts before
    // commit, so this approval does not publish a removal that might still roll back.
    events::audit(
        conn,
        now,
        NewAudit {
            operator: operator.clone(),
            action: AuditAction::Delete,
            target: AuditTarget::Device(route.device),
            client: *schema_dependency::<ClientAddr>(ctx)?,
            change: trail::reviewed_removal_change(
                &route,
                view::redirect_host(&route).as_deref(),
                (request.id, request.revision),
            ),
        },
    )
    .await
    .map_err(internal)?;
    Ok(saved)
}

async fn locked_target(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    owner: OperatorId,
    (request, submitted): (&store::Request, &[u8; 32]),
) -> Result<routes::Route> {
    if !routes::lock_removal(conn, request.route_id)
        .await
        .map_err(to_graphql)?
    {
        return Err(changed());
    }
    let (route, _) = snapshot(conn, request).await?.ok_or_else(changed)?;
    let current = digest::review(ctx, owner, request, &route)?;
    if !digest::matches(current.as_ref(), submitted) {
        return Err(changed());
    }
    Ok(route)
}

fn changed() -> async_graphql::Error {
    coded(
        "The route or its review changed. Open the request again.",
        ErrorCode::Conflict,
    )
}

fn expired() -> async_graphql::Error {
    coded(
        "The route removal approval expired. Open the request again.",
        ErrorCode::Conflict,
    )
}
