//! `application_back` (K10 Section 6.4.9): no file comes from the hub; the program reads the kept
//! version, starts it, and waits for health as an apply does.
use std::time::Duration;

use chrono::Utc;
use daemon_core::wire::{ApplicationBack, Held, WorkState};
use serde_json::Value;
use tokio::time::Instant;

use crate::{applications::Client, hub::TIMEOUT};

use super::{
    super::{State, execution::Authority, write},
    End, Lease, started,
};

/// The most seconds of an `application_back` (K10 Section 4).
const MOST_SECONDS: u64 = 600;

struct Work {
    lifetime: Duration,
    lease: daemon_core::wire::Lease,
}

impl Work {
    fn read(item: &Value) -> Option<Self> {
        let parameters: ApplicationBack =
            serde_json::from_value(item["parameters"].clone()).ok()?;
        if parameters.application.is_nil()
            || parameters.data
            || item["parameters"]["application"].as_str()? != parameters.application.to_string()
            || !item["secrets"].as_array()?.is_empty()
            || item["project"] != Value::Null
            || item.get("repository").is_some()
        {
            return None;
        }
        let seconds = item["limits"]["seconds"]
            .as_u64()
            .filter(|seconds| (1..=MOST_SECONDS).contains(seconds))?;
        Some(Self {
            lifetime: Duration::from_secs(seconds),
            lease: serde_json::from_value(item["lease"].clone()).ok()?,
        })
    }
}

pub(in crate::runtime::source_work::hosting) async fn run(
    state: State,
    client: &Client,
    authority: &Authority,
    (held, item): (Held, &Value),
) {
    let started_at = Instant::now();
    let mut end = match Work::read(item) {
        Some(work) => back(&state, (client, authority), (held, item), work)
            .await
            .unwrap_or_else(|end| end),
        None => End::Refused("member_unknown"),
    };
    let configuration = end.configuration();
    if let Some(report) = end.report(held, started_at.elapsed().as_secs()) {
        write(&state, |journal| {
            journal.result_with_configuration(report, configuration)
        });
    } else {
        write(&state, |journal| journal.settle(held, Utc::now()));
    }
}

async fn back(
    state: &State,
    (client, authority): (&Client, &Authority),
    (held, item): (Held, &Value),
    work: Work,
) -> Result<End, End> {
    let mut lease = Lease::new(
        (authority, held),
        work.lease,
        work.lifetime,
        daemon_core::wire::WorkType::ApplicationBack,
    );
    match lease.confirm(WorkState::Preparing).await {
        Ok(_) => (),
        Err(end @ End::Stopped(_)) => return Err(end),
        Err(_) => return Err(End::Lost),
    }
    let owner_deadline = Instant::now() + work.lifetime + TIMEOUT;
    let prepared = lease
        .while_held(WorkState::Preparing, client.stage_back(item))
        .await?
        .map_err(End::Failed)?;
    started(state, held, (prepared, &mut lease, true), owner_deadline).await
}
