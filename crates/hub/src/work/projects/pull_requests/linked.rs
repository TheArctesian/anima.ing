//! What GitHub says now of a pull request that a different domain keeps a link to: the piece of a
//! workstream (WKS-006). Only the facts, never a text of GitHub.

use async_graphql::{Context, ID, Result};
use provider_github::live::{
    checks,
    pulls::{self as github, PullState},
};
use source_exchange::{Body, Problem, Request, Response};

use super::{
    graphql::ONE,
    views::{MergeState, merge_state},
};
use crate::{
    engine::sources::{self, Keep, Scheduling},
    ids::RepositoryId,
    work::projects::{self, Readable, forge},
};

/// Where a pull request stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Progress {
    Open {
        /// GitHub says CLEAN: no conflict, and the checks passed.
        clean: bool,
    },
    /// Closed with no merge.
    Closed,
    /// By the hub or by a person.
    Merged {
        /// The branch that it went into.
        base: String,
        /// That branch is the default branch of the repository, as the last sync read it; false
        /// when the hub does not know the default branch.
        into_default: bool,
        /// The merge commit: 40 lower-case hex digits; `None` when GitHub gave none.
        commit: Option<String>,
    },
}

/// The progress of pull request `number` of `repository`; `None` when GitHub has no such pull
/// request. One live read of the request, counted against its budget. GitHub's last good answer,
/// at most one hour old, stands in for a read that failed.
///
/// # Errors
/// As the K1 root `pullRequest`: `CONFLICT` while Projects is off or the repository cannot be
/// read now, `UNAVAILABLE` when GitHub does not answer or the request asked too often. Fixed
/// words.
pub(crate) async fn linked(
    ctx: &Context<'_>,
    repository: RepositoryId,
    number: u64,
) -> Result<Option<Progress>> {
    let target = forge::target(ctx, &ID(repository.to_string())).await?;
    let request = github::one_request(&target.name, number);
    let Some(reply) = forge::read(ctx, &target, request, ONE).await? else {
        return Ok(None);
    };
    let detail = forge::parsed(&reply, github::one_parse)?;
    Ok(Some(progress(detail, target.default_branch.as_deref())))
}

fn progress(detail: github::PullDetail, default_branch: Option<&str>) -> Progress {
    match detail.pull.state {
        PullState::Open => Progress::Open {
            clean: merge_state(detail.mergeable_state) == MergeState::Clean,
        },
        PullState::Closed => Progress::Closed,
        PullState::Merged => Progress::Merged {
            into_default: default_branch == Some(&detail.pull.base_branch),
            commit: detail.pull.merge_sha.as_deref().and_then(commit),
            base: detail.pull.base_branch,
        },
    }
}

/// GitHub did not say it, or the hub cannot read the repository now. Fixed words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("GitHub did not answer the read of a pull request")]
pub(crate) struct Unanswered;

/// The reads of pull requests with no request of a person.
pub struct LivePulls(pub Scheduling);

impl LivePulls {
    /// As [`linked`], and whether the checks of an open pull request ended with a failure. `None` when
    /// GitHub has no such pull request.
    pub(crate) async fn now(
        &self,
        repository: RepositoryId,
        number: u64,
    ) -> Result<Option<(Progress, bool)>, Unanswered> {
        now(&self.0, repository, number).await
    }
}

async fn now(
    s: &Scheduling,
    repository: RepositoryId,
    number: u64,
) -> Result<Option<(Progress, bool)>, Unanswered> {
    let target = projects::readable(&s.pool, repository).await;
    let target = target.ok_or(Unanswered)?;
    let request = github::one_request(&target.name, number);
    let Some(detail) = read(s, &target, request, github::one_parse).await? else {
        return Ok(None);
    };
    let open = matches!(detail.pull.state, PullState::Open);
    if open && merge_state(detail.mergeable_state) == MergeState::Unknown {
        // GitHub computes it now: that is no new fact.
        return Err(Unanswered);
    }
    let head = detail.pull.head_sha.clone();
    let progress = progress(detail, target.default_branch.as_deref());
    let failed = progress == Progress::Open { clean: false } && failed(s, &target, &head).await?;
    Ok(Some((progress, failed)))
}

/// Whether no check of `head` runs any more and one failed.
async fn failed(s: &Scheduling, target: &Readable, head: &str) -> Result<bool, Unanswered> {
    let request = checks::check_runs_request(&target.name, head, 1);
    let runs = read(s, target, request, checks::check_runs_parse).await?;
    let request = checks::status_request(&target.name, head, 1);
    let statuses = read(s, target, request, checks::status_parse).await?;
    let (Some(runs), Some(statuses)) = (runs, statuses) else {
        return Ok(false);
    };
    let counts = checks::count(&runs, &statuses);
    Ok(counts.failed > 0 && counts.pending == 0)
}

/// One fresh answer of GitHub; `None` for 404.
async fn read<T>(
    s: &Scheduling,
    target: &Readable,
    request: Result<Request, Problem>,
    parse: fn(&Response<'_>) -> Result<T, Problem>,
) -> Result<Option<T>, Unanswered> {
    let request = request.map_err(|_| Unanswered)?;
    let reply = sources::ask(s, target.account, &request, Keep::never()).await;
    let reply = reply.map_err(|_| Unanswered)?;
    if reply.stale() {
        return Err(Unanswered);
    }
    let response = reply.response();
    match (response.status, &response.body) {
        (404, _) => Ok(None),
        (200, Body::Read(_)) => parse(&response).map(Some).map_err(|_| Unanswered),
        _ => Err(Unanswered),
    }
}

/// A commit ID of GitHub as 40 lower-case hex digits; `None` for anything else.
fn commit(sha: &str) -> Option<String> {
    let hex = sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit());
    hex.then(|| sha.to_ascii_lowercase())
}
