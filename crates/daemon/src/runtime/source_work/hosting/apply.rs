//! Fetch an apply's one-use inputs, then supervise its fenced local execution.
pub(super) mod adopted;
pub(super) mod back;
mod cancel;
mod lease;
mod outcome;
mod replies;

use std::time::Duration;

use anima_applications_wire::Health;
use anima_applications_wire::configuration::Projection;
use chrono::Utc;
use daemon_core::wire::{
    ApplicationApply, COMPOSE_FILE, ENVIRONMENT_FILE, Held, Reported, StopReason, WorkState,
};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use tokio::time::{self, Instant};

use crate::{
    applications::{self, ApplyFiles, Client},
    hub::{TIMEOUT, answer::Answer, work::ReleasedSecret},
    model::fetch::hex,
};

use super::{
    State,
    execution::{Authority, relinquished},
    reports, write,
};
use lease::Lease;

enum End {
    Refused(&'static str),
    Failed(&'static str),
    Applied(Health),
    WentBack(Health, bool),
    Configured(Health, Option<Projection>),
    WentBackConfigured(Health, bool, Option<Projection>),
    Stopped(StopReason),
    /// A cancel ended the apply with no change (K10 Section 6.4.6, HOST-070).
    Cancelled,
    Expired,
    Lost,
}

struct Work {
    parameters: ApplicationApply,
    lifetime: Duration,
    lease: daemon_core::wire::Lease,
}

impl Work {
    fn read(item: &Value) -> Option<Self> {
        let parameters: ApplicationApply =
            serde_json::from_value(item["parameters"].clone()).ok()?;
        if parameters.application.is_nil()
            || item["parameters"]["application"].as_str()? != parameters.application.to_string()
            || parameters.keep > 1
            || !is_hash(&parameters.file_sha256)
            || !parameters.environment_sha256.as_deref().is_none_or(is_hash)
            || item["project"] != Value::Null
            || item.get("repository").is_some()
        {
            return None;
        }
        let purposes = item["secrets"].as_array()?;
        let required: &[&str] = if parameters.environment_sha256.is_some() {
            &[COMPOSE_FILE, ENVIRONMENT_FILE]
        } else {
            &[COMPOSE_FILE]
        };
        if purposes.len() != required.len()
            || !required
                .iter()
                .all(|name| purposes.iter().any(|purpose| purpose == *name))
        {
            return None;
        }
        let seconds = item["limits"]["seconds"]
            .as_u64()
            .filter(|seconds| (1..=1800).contains(seconds))?;
        Some(Self {
            parameters,
            lifetime: Duration::from_secs(seconds),
            lease: serde_json::from_value(item["lease"].clone()).ok()?,
        })
    }
}

fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

pub(super) async fn run(
    state: State,
    client: &Client,
    authority: &Authority,
    (held, item): (Held, &Value),
) {
    let started = Instant::now();
    let mut end = match Work::read(item) {
        Some(work) => apply(&state, (client, authority), (held, item), work)
            .await
            .unwrap_or_else(|end| end),
        None => End::Refused("member_unknown"),
    };
    let configuration = end.configuration();
    if let Some(report) = end.report(held, started.elapsed().as_secs()) {
        write(&state, |journal| {
            journal.result_with_configuration(report, configuration)
        });
    } else {
        write(&state, |journal| journal.settle(held, Utc::now()));
    }
}

async fn apply(
    state: &State,
    (client, authority): (&Client, &Authority),
    (held, item): (Held, &Value),
    work: Work,
) -> Result<End, End> {
    let mut lease = Lease::new(
        (authority, held),
        work.lease,
        work.lifetime,
        daemon_core::wire::WorkType::ApplicationApply,
    );
    lease.step("fetch_files");
    match lease.confirm(WorkState::Preparing).await {
        Ok(_) => (),
        Err(end @ (End::Stopped(_) | End::Cancelled)) => return Err(end),
        Err(_) => return Err(End::Lost),
    }
    let files = fetch((client, authority), held, &mut lease, &work.parameters).await?;
    let owner_deadline = Instant::now() + work.lifetime + TIMEOUT;
    lease.step("stage");
    let prepared = lease
        .while_held(WorkState::Preparing, client.stage_apply(item, files))
        .await?
        .map_err(End::Failed)?;
    started(state, held, (prepared, &mut lease, false), owner_deadline).await
}

/// Fence the attempt, send the start, and follow the program to its end with the wait for health.
async fn started(
    state: &State,
    held: Held,
    (prepared, lease, back): (applications::StagedApply, &mut Lease<'_>, bool),
    owner_deadline: Instant,
) -> Result<End, End> {
    if !write(state, |journal| journal.fence(held)) {
        return Err(End::Lost);
    }
    let ack = confirm_start(lease, &prepared).await?;
    let (configured, cancellable) = (prepared.configured(), prepared.cancellable());
    let stream = time::timeout_at(lease.end(), prepared.start(ack))
        .await
        .map_err(|_| End::Failed("orphan"))?
        .map_err(|_| End::Failed("orphan"))?;
    lease.cancel.started(cancellable);
    match replies::observe(stream, lease, owner_deadline, (None, configured)).await? {
        End::Applied(_) | End::Configured(..) if back => Err(End::Failed("orphan")),
        End::WentBack(..) | End::WentBackConfigured(..) if !back => Err(End::Failed("orphan")),
        end => Ok(end),
    }
}

/// Report the step `pull_and_start` before the start. For an item that the hub offered as
/// cancellable and that starts plain, report the step `start` too, so that the hub refuses a
/// cancel; the daemon drops a cancel that the hub took before it read that step (K10 Section
/// 6.4.6).
async fn confirm_start(
    lease: &mut Lease<'_>,
    prepared: &applications::StagedApply,
) -> Result<Reported, End> {
    lease.step("pull_and_start");
    let ack = lease.confirm(WorkState::Running).await?;
    if !prepared.plain_though_marked() {
        return Ok(ack);
    }
    lease.cancel.started(false);
    lease.step("start");
    lease.confirm(WorkState::Running).await
}

async fn fetch(
    enrollment: (&Client, &Authority),
    held: Held,
    lease: &mut Lease<'_>,
    parameters: &ApplicationApply,
) -> Result<ApplyFiles, End> {
    let compose = read_file(
        enrollment,
        held,
        lease,
        (COMPOSE_FILE, &parameters.file_sha256),
    )
    .await?;
    let environment = if let Some(hash) = &parameters.environment_sha256 {
        lease.confirm(WorkState::Preparing).await?;
        Some(read_file(enrollment, held, lease, (ENVIRONMENT_FILE, hash)).await?)
    } else {
        None
    };
    let files = ApplyFiles {
        compose,
        environment,
    };
    if !files.live() {
        return Err(End::Failed("secret_failed"));
    }
    Ok(files)
}

async fn read_file(
    (client, authority): (&Client, &Authority),
    held: Held,
    lease: &Lease<'_>,
    (purpose, hash): (&'static str, &str),
) -> Result<ReleasedSecret, End> {
    if !client.current().await {
        return Err(End::Lost);
    }
    let call = authority.hub.apply_file(&authority.token, held, purpose);
    let reply = time::timeout_at(lease.end(), call).await;
    if !client.current().await {
        return Err(End::Lost);
    }
    match reply {
        Ok(Answer::Accepted(file)) if hex(&Sha256::digest(file.bytes())) == hash => Ok(file),
        Ok(Answer::Refused(code)) if relinquished(code) => Err(End::Lost),
        _ => Err(End::Failed("secret_failed")),
    }
}
