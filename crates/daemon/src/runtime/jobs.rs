//! The jobs of the work route on Linux and on a Mac (task W4 of the projects and builds plan; K10):
//! the daemon asks the hub for a `runner` item each 10 seconds, only while the switch is on, the
//! owner set a list of repositories (R-185), the machine is clean, and the jobs program says that it
//! can make the isolation (PRO-064). On Linux the jobs program runs each job in its own rootless
//! container, as a different user (PRO-065); on a Mac it runs each job natively as the build user
//! (PRO-022, PRO-024), and the kind `native` exists only while the admin step made the settings of
//! root. The daemon holds the lease and the secrets, and gives no token to a job (PRO-006).
//!
//! A `build` has no steps that run in a job until task A2, so the claim names no `build`. On
//! `AnimaOS` the source work files the one claim of the device (SF-011), so this loop does not run
//! there.

use std::{net::IpAddr, path::Path, time::Duration};

use daemon_core::{
    wire::{
        BuildRecipes, Claim, DaemonToken, Free, Switch, WorkArchitecture, WorkJob, WorkKind,
        WorkOs, WorkState, WorkType,
    },
    work::{
        checks::{self, Checked, Machine},
        container::{self, MachineLimits},
        holding::Held as Why,
        permitted::Repositories,
        record::{self, Outcome},
        refusal::{self, Cause},
        socket::{Ask, Job, Purpose},
        steps::{self, LOWEST_RUNNER},
    },
};
use tokio::time::Instant;
use zeroize::Zeroizing;

use super::HubTarget;
use crate::{
    config::{home::Home, origin::Reach},
    hub::answer::Answer,
    work_machine, work_switch,
};

mod client;
mod holder;
mod lines;
#[cfg(test)]
mod tests;

use client::{JobsProgram, Session, tell};
use holder::{Holder, after_clean};

/// How often the daemon asks for work while it can take a job (K10 Section 4).
const CLAIM_EVERY: Duration = Duration::from_secs(10);

/// The one kind of job of Linux in this version: a container (PRO-024).
#[cfg(target_os = "linux")]
const KINDS: [WorkKind; 1] = [WorkKind::Container];

/// The one kind of job of a Mac: native, as the build user (PRO-024).
#[cfg(target_os = "macos")]
const KINDS: [WorkKind; 1] = [WorkKind::Native];

#[cfg(target_os = "linux")]
const OS: WorkOs = WorkOs::Linux;

#[cfg(target_os = "macos")]
const OS: WorkOs = WorkOs::Macos;

pub(super) async fn run(home: Home, target: HubTarget) {
    if std::env::var("ANIMA_MANAGED_CODE").as_deref() == Ok("1") {
        return;
    }
    // A secret of a job comes over the enrolled HTTPS connection only.
    if !matches!(target.origin.reach(), Reach::Https(_)) {
        return;
    }
    let mut ticks = tokio::time::interval(CLAIM_EVERY);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        let Some(jobs) = JobsProgram::of_machine() else {
            continue;
        };
        if let Some((token, job)) = claim(home.dir(), &target, &jobs).await {
            hold(home.dir(), (&target, &token), &jobs, &job).await;
        }
    }
}

/// The addresses of the hub, which the network rule of the jobs must deny (PRO-064).
async fn hub_addresses(target: &HubTarget) -> Vec<IpAddr> {
    let Reach::Https(url) = target.origin.reach() else {
        return Vec::new();
    };
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return Vec::new();
    };
    tokio::net::lookup_host((host, port)).await.map_or_else(
        |_| Vec::new(),
        |found| found.map(|address| address.ip()).collect(),
    )
}

/// Whether the machine may ask for a job now, with its list of repositories.
async fn may_claim(dir: &Path, target: &HubTarget, jobs: &JobsProgram) -> Option<Repositories> {
    if !work_switch::is_on(dir).unwrap_or(false) {
        return None;
    }
    let repositories = work_machine::repositories(dir).ok()??;
    let readiness = jobs.ready(hub_addresses(target).await).await?;
    if work_machine::is_unclean(dir) {
        if !readiness.clean || work_machine::set_unclean(dir, false).is_err() {
            return None;
        }
        tracing::info!("A clean-up removed each thing of the earlier jobs; the machine is clean.");
    }
    readiness.ready.then_some(repositories)
}

fn runner_claim(device: uuid::Uuid) -> Option<Claim> {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => WorkArchitecture::X86_64,
        "aarch64" => WorkArchitecture::Aarch64,
        _ => return None,
    };
    let limits = MachineLimits::default();
    Some(Claim {
        build_recipes: Some(BuildRecipes::try_from(Vec::new()).ok()?),
        device,
        switch: Switch::On,
        applications: Switch::Off,
        types: vec![WorkType::Runner],
        kinds: KINDS.to_vec(),
        os: OS,
        architecture,
        free: Free {
            slots: 1,
            memory_bytes: limits.memory_bytes,
            disk_bytes: limits.disk_bytes,
        },
        holds: Vec::new(),
        unclean: false,
        public_ports: None,
        graphics_processors: None,
        // A runner claim never has `applications` on, so it carries no list (K10 Section 7).
        adopted: None,
        model_formats: Vec::new(),
    })
}

async fn claim(
    dir: &Path,
    target: &HubTarget,
    jobs: &JobsProgram,
) -> Option<(DaemonToken, WorkJob)> {
    let repositories = may_claim(dir, target, jobs).await?;
    let credential = target.credential().await?;
    let claim = runner_claim(target.device)?;
    let Answer::Accepted(Some(item)) = target.hub.claim_work(&credential.token, &claim).await
    else {
        return None;
    };
    let machine = Machine {
        switch_on: true,
        policy_permits: true,
        kinds: &KINDS,
        isolation: &KINDS,
        unclean: false,
        repositories: &repositories,
        lowest_runner: LOWEST_RUNNER,
    };
    match checks::check(&item, &machine) {
        Checked::Start(job) => Some((credential.token, *job)),
        Checked::Refuse { id, attempt, cause } => {
            let entry = record::entry(
                &item,
                (id, attempt),
                (Outcome::Refused, Some(cause.as_str())),
                chrono::Utc::now(),
            );
            if let Err(error) = work_machine::log(dir, &entry) {
                tracing::warn!(%error, "The log of the machine could not be written.");
            }
            refuse(target, &credential.token, (id, attempt), cause).await;
            None
        }
        Checked::Drop => None,
    }
}

async fn refuse(
    target: &HubTarget,
    token: &DaemonToken,
    (id, attempt): (uuid::Uuid, u32),
    cause: Cause,
) {
    let report = refusal::report(id, attempt, cause);
    if let Ok(body) = serde_json::to_value(&report) {
        let _ = target.hub.report_work(token, &body).await;
    }
}

/// The job of the jobs program for a checked item; `None` for a type with no steps here.
fn job_of(job: &WorkJob) -> Option<Job> {
    let secrets = job
        .secrets
        .iter()
        .map(|purpose| Purpose::parse(purpose))
        .collect::<Option<Vec<_>>>()?;
    Some(Job {
        id: job.id,
        attempt: job.attempt,
        steps: steps::for_job(job)?,
        limits: container::lower(&job.limits, &MachineLimits::default()),
        secrets,
    })
}

/// Writes the entry of the job in the log of the machine and asks the jobs program for its
/// isolation; refuses the job to the hub when either fails.
async fn begin(
    dir: &Path,
    (target, token): (&HubTarget, &DaemonToken),
    jobs: &JobsProgram,
    job: &WorkJob,
) -> Option<Session> {
    let held = (job.id, job.attempt);
    let Some(asked) = job_of(job) else {
        refuse(target, token, held, Cause::TypeUnknown).await;
        return None;
    };
    // SF-012: the entry is written before `preparing`, and no job starts without it.
    if let Err(error) = work_machine::log(dir, &record::taken(job, chrono::Utc::now())) {
        tracing::warn!(%error, "The log of the machine could not be written.");
        refuse(target, token, held, Cause::NoIsolation).await;
        return None;
    }
    let session = jobs.prepare(asked).await;
    if session.is_none() {
        refuse(target, token, held, Cause::NoIsolation).await;
    }
    session
}

/// Holds one job from its entry in the log of the machine to its final report.
async fn hold(
    dir: &Path,
    (target, token): (&HubTarget, &DaemonToken),
    jobs: &JobsProgram,
    job: &WorkJob,
) {
    // A machine that runs a job does not start an update (ROL-028).
    #[cfg(target_os = "linux")]
    let _busy = crate::update::report::Busy::hold();
    let Some(session) = begin(dir, (target, token), jobs, job).await else {
        return;
    };
    let mut holder = Holder {
        target,
        token,
        job,
        hidden: vec![Zeroizing::new(token.expose().to_owned())],
        log: lines::Log::default(),
        state: WorkState::Preparing,
        why: Why::Ran,
        last_reached: Instant::now(),
        started: Instant::now(),
    };
    let answered = holder.report(None).await;
    if holder.decide(answered) == Some(false) {
        return;
    }
    let session = give_secrets(&mut holder, session).await;
    let ((ending, cleaned), reports) = holder.run(session).await;
    after_clean(dir, cleaned);
    if reports {
        holder.finish(ending, cleaned).await;
    }
}

/// Asks the hub for each secret after the isolation exists, and gives it to the jobs program
/// (K10 Section 8); then the job runs. A refused or lost secret stops the job (`secret_failed`).
async fn give_secrets(holder: &mut Holder<'_>, mut session: Session) -> Session {
    let purposes = job_of(holder.job).map_or_else(Vec::new, |job| job.secrets);
    for purpose in purposes {
        let answer = holder
            .target
            .hub
            .job_secret(holder.token, holder.held(), purpose)
            .await;
        let Answer::Accepted(secret) = answer else {
            holder.why = Why::SecretFailed;
            break;
        };
        holder.hidden.push(Zeroizing::new(
            String::from_utf8_lossy(secret.bytes()).into_owned(),
        ));
        if !session.secret(purpose, secret.bytes()).await {
            holder.why = Why::SecretFailed;
            break;
        }
    }
    let ask = if holder.why == Why::Ran {
        holder.state = WorkState::Running;
        Ask::Run
    } else {
        Ask::Stop
    };
    let _ = tell(&mut session.writer, &ask).await;
    session
}
