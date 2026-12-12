//! Execute a committed DNS attempt within both authority and monotonic deadlines.

use std::time::Duration;

use async_graphql::{Context, Result};
use tokio::time::Instant;

use crate::{
    fleet::access::Identity,
    work::routes::{Route, proof::Read, scoped_dns::Check},
};

use super::{Attempt, HostingRouteCheckRequest, Locked, clock, complete, current};

// Reserve time within the attempt for the version-fenced receipt transaction.
const DNS_LIMIT: Duration = Duration::from_secs(8);

pub(super) async fn execute(
    ctx: &Context<'_>,
    identity: &Identity,
    locked: &Locked,
    attempt: Attempt,
) -> Result<HostingRouteCheckRequest> {
    let id = locked.request.id;
    let Attempt {
        id: attempt,
        deadline,
        wall_deadline,
        dns,
    } = attempt;
    let remaining = (deadline - clock(ctx)?.now()).to_std().unwrap_or_default();
    if remaining.is_zero() {
        return current(ctx, identity, id).await;
    }
    let budget = DNS_LIMIT
        .min(remaining)
        .min(wall_deadline.saturating_duration_since(Instant::now()));
    if budget.is_zero() {
        return current(ctx, identity, id).await;
    }
    let clock = clock(ctx)?;
    let active = || clock.now() < deadline && Instant::now() < wall_deadline;
    let observation = tokio::time::timeout(budget, observe(ctx, &dns, &locked.route, &active))
        .await
        .unwrap_or(Read::Failed);
    match tokio::time::timeout_at(
        wall_deadline,
        complete(ctx, identity, (id, attempt), observation),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => current(ctx, identity, id).await,
    }
}

async fn observe(
    ctx: &Context<'_>,
    dns: &Check,
    route: &Route,
    active: &(impl Fn() -> bool + Sync),
) -> Read {
    if !active() {
        return Read::Failed;
    }
    #[cfg(feature = "test-support")]
    if let Some(stub) = ctx.data_opt::<super::super::TestDns>() {
        return (stub.0)(route.name.as_str().into()).await;
    }
    #[cfg(not(feature = "test-support"))]
    let _ = ctx;
    dns.read(&route.token, active).await
}
