//! Self-hosted approval and pending route registration in one transaction.

use std::time::Duration;

use async_graphql::{Context, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    HostingRouteApprovalInput, HostingRouteRequest, Intent, browser, changed, clock,
    observation::PortObservation, parse, request_view, store,
};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::{
        access::{
            Identity, Recheck, SameOrigin, fresh_hosting_totp, lock_factor_account,
            lock_hosting_browser,
        },
        credentials::{Secret, Vault},
        devices::{self, Device},
        events::{Bus, ClientAddr, Trail},
    },
    work::{
        jobs::lock_application_binding,
        routes::{
            self, NewRoute, Settings,
            graphql::{settings, to_graphql, trail},
            kinds::{Access, Kind, Shape},
        },
    },
};

#[cfg(test)]
mod tests;

const APPROVAL_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) async fn approve(
    ctx: &Context<'_>,
    input: HostingRouteApprovalInput,
) -> Result<HostingRouteRequest> {
    let reviewer = browser::reviewer(ctx, "approveHostingRouteRequest")?;
    if ctx.data_opt::<SameOrigin>().is_none() || !browser::self_hosted(ctx)? {
        return Err(coded(
            "Approve this request from its self-hosted browser page.",
            ErrorCode::Forbidden,
        ));
    }
    let id = parse(&input.id, "id")?;
    let code = Secret::from(input.totp_code);
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let (request, session_expires) = lock(&mut tx, reviewer, id).await?;
    let clock = clock(ctx)?;
    let now = clock.now();
    if session_expires <= now {
        return Err(unavailable());
    }
    if request.revision != input.revision {
        return Err(coded(
            "The route request revision changed. Open it again.",
            ErrorCode::Conflict,
        ));
    }
    if request.route_id.is_some() {
        tx.commit().await.map_err(internal)?;
        return Ok(request_view(request, now, true));
    }
    if request.expires_at <= now {
        return Err(expired());
    }
    let verified = fresh_hosting_totp(
        &mut tx,
        (
            schema_dependency::<Vault>(ctx)?,
            schema_dependency::<Bus>(ctx)?,
        ),
        reviewer,
        (std::str::from_utf8(code.expose()).map_err(internal)?, now),
    )
    .await
    .map_err(internal)?;
    if verified != Recheck::Passed {
        tx.commit().await.map_err(internal)?;
        return Err(browser::factor_refusal(verified));
    }
    let deadline = request
        .expires_at
        .min(session_expires)
        .min(now + TimeDelta::seconds(30));
    let receipt = record_route(ctx, &mut tx, reviewer, (&request, now, deadline)).await?;
    if clock.now() >= deadline {
        return Err(expired());
    }
    tx.commit().await.map_err(internal)?;
    Ok(request_view(receipt, clock.now(), true))
}

async fn record_route(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    reviewer: &Identity,
    (request, now, deadline): (&store::Request, DateTime<Utc>, DateTime<Utc>),
) -> Result<store::Request> {
    let (route, machine) = tokio::time::timeout(
        APPROVAL_TIMEOUT,
        register(ctx, conn, &request.intent.0, now),
    )
    .await
    .map_err(|_| expired())??;
    let approved_at = clock(ctx)?.now();
    if approved_at >= deadline {
        return Err(expired());
    }
    let result = store::registered(
        conn,
        request.id,
        (route.id, reviewer.hosting_requester(), approved_at),
    )
    .await
    .map_err(internal)?;
    let mut entry = trail::added(&route, &machine);
    entry.message = format!(
        "Private route {} registered and awaiting proof.",
        route.name
    );
    entry.change["hostingRequestId"] = json!(request.id);
    let operator = reviewer.operator().ok_or_else(unavailable)?;
    Trail::new(
        schema_dependency::<Bus>(ctx)?,
        (operator.clone(), *schema_dependency::<ClientAddr>(ctx)?),
        approved_at,
    )
    .write(conn, entry)
    .await
    .map_err(internal)?;
    Ok(result)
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

async fn register(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    intent: &Intent,
    now: DateTime<Utc>,
) -> Result<(routes::Route, Device)> {
    routes::routing_here(cfg!(unix)).map_err(to_graphql)?;
    let db = pool(ctx)?;
    let settings = settings(ctx)?;
    let (machine, current) =
        super::observation::observe(ctx, (intent.application, intent.device, intent.port), now)
            .await?;
    if machine.updated_at != intent.device_revision || current != intent.observation {
        return Err(changed());
    }
    let route = add_pending((db, &settings), conn, (intent, &current), now).await?;
    Ok((route, machine))
}

async fn add_pending(
    state: (&PgPool, &Settings),
    conn: &mut PgConnection,
    (intent, current): (&Intent, &PortObservation),
    now: DateTime<Utc>,
) -> Result<routes::Route> {
    let new = NewRoute {
        application: intent.application,
        device: intent.device,
        name: intent.name.clone(),
        shape: Shape {
            kind: Kind::Web,
            access: Access::Private,
            port: Some(i64::from(intent.port)),
            listen_port: None,
            protocol: None,
            redirect_to: None,
        },
    };
    let added = routes::add(state, conn, &new, now)
        .await
        .map_err(to_graphql)?;
    let version = devices::lock_hosting_revision(conn, intent.device)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => changed(),
            error => internal(error),
        })?;
    let bound = lock_application_binding(conn, intent.application.into(), intent.device)
        .await
        .map_err(internal)?;
    if version != intent.device_revision
        || !bound
        || added.same_site_as_hub != intent.same_site
        || added
            .route
            .address
            .is_none_or(|address| address.ip().to_canonical() != current.target_ip)
    {
        return Err(changed());
    }
    Ok(added.route)
}

fn unavailable() -> async_graphql::Error {
    coded(
        "That private route request is unavailable.",
        ErrorCode::NotFound,
    )
}

fn expired() -> async_graphql::Error {
    coded(
        "The private route approval expired. Review the request again.",
        ErrorCode::Conflict,
    )
}
