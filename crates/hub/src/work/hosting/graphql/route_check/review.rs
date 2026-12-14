//! Serve one route-check request to its originating credential or operator browser.

use async_graphql::{Context, ID, Result};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    api_errors::{internal, pool},
    fleet::{access::Identity, devices},
    ids::{DeviceId, OperatorId, TokenId},
    work::routes::{self, Route, graphql::settings, scoped_dns::Check},
};

use super::{
    Blocker, HostingRouteCheckRequest, Request, Requester, clock, config, fingerprint,
    lock_account, pending_blocker, store,
};

pub(super) enum Reader<'a> {
    Requester(TokenId),
    Reviewer(&'a Identity),
}

pub(super) async fn read(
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

fn expiry(origin: Option<DateTime<Utc>>, reviewer: Option<DateTime<Utc>>) -> Option<DateTime<Utc>> {
    origin.into_iter().chain(reviewer).min()
}
