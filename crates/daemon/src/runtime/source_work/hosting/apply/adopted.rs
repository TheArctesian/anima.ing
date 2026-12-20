//! Start, stop or update an adopted Compose project in place (K10 Section 6.4.7).
use std::time::Duration;

use anima_applications_wire::Health;
use chrono::Utc;
use daemon_core::wire::{AdoptedApply, AdoptedVerb, Held, WorkState};
use serde_json::Value;
use tokio::time::{self, Instant};

use crate::{
    applications::{Client, NotStaged},
    hub::TIMEOUT,
};

use super::{End, Lease, State, replies::observe, write};
use crate::runtime::source_work::hosting::execution::Authority;

pub(in crate::runtime::source_work::hosting) async fn run(
    state: State,
    client: &Client,
    authority: &Authority,
    (held, item): (Held, &Value),
) {
    let started = Instant::now();
    let end = match read(item) {
        Some(work) => match adopted(&state, (client, authority), (held, item), work).await {
            Ok(health) => End::Applied(health),
            Err(end) => end,
        },
        None => End::Refused("member_unknown"),
    };
    if let Some(report) = end.report(held, started.elapsed().as_secs()) {
        write(&state, |journal| journal.result(report));
    } else {
        write(&state, |journal| journal.settle(held, Utc::now()));
    }
}

fn read(item: &Value) -> Option<(daemon_core::wire::Lease, Duration, AdoptedVerb)> {
    let parameters: AdoptedApply = serde_json::from_value(item["parameters"].clone()).ok()?;
    let seconds = item["limits"]["seconds"]
        .as_u64()
        .filter(|seconds| (1..=1800).contains(seconds))?;
    if !parameters.permitted()
        || item["project"] != Value::Null
        || item.get("repository").is_some()
        || item["secrets"]
            .as_array()
            .is_none_or(|secrets| !secrets.is_empty())
    {
        return None;
    }
    let lease = serde_json::from_value(item["lease"].clone()).ok()?;
    Some((lease, Duration::from_secs(seconds), parameters.action))
}

async fn adopted(
    state: &State,
    (client, authority): (&Client, &Authority),
    (held, item): (Held, &Value),
    (initial, lifetime, action): (daemon_core::wire::Lease, Duration, AdoptedVerb),
) -> Result<Health, End> {
    let mut lease = Lease::new(
        (authority, held),
        initial,
        lifetime,
        daemon_core::wire::WorkType::AdoptedApply,
    );
    let owner_deadline = Instant::now() + lifetime + TIMEOUT;
    // As a container action, the owner checks the item before the first report (K10 Section 6.4).
    let staged = time::timeout_at(lease.end(), client.stage_adopted(item))
        .await
        .map_err(|_| End::Expired)?
        .map_err(|refusal| match refusal {
            NotStaged::Refused(cause) => End::Refused(cause),
            NotStaged::Failed(cause) => End::Failed(cause),
        })?;
    match lease.confirm(WorkState::Preparing).await {
        Ok(_) => (),
        Err(end @ End::Stopped(_)) => return Err(end),
        Err(_) => return Err(End::Lost),
    }
    if !write(state, |journal| journal.fence(held)) {
        return Err(End::Lost);
    }
    let ack = lease.confirm(WorkState::Running).await?;
    let stream = time::timeout_at(lease.end(), staged.start(ack))
        .await
        .map_err(|_| End::Failed("orphan"))?
        .map_err(|_| End::Failed("orphan"))?;
    // An adopted project never goes back to kept images (K10 Section 6.4.7).
    match observe(stream, &mut lease, owner_deadline, (Some(action), false)).await? {
        End::Applied(health) => Ok(health),
        _ => Err(End::Failed("orphan")),
    }
}
