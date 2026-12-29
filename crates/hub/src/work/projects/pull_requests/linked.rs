//! What GitHub says now of a pull request that a different domain keeps a link to: the piece of a
//! workstream (WKS-006). Only the facts, never a text of GitHub.

use async_graphql::{Context, ID, Result};
use provider_github::live::pulls::{self as github, PullState};

use super::{
    graphql::ONE,
    views::{MergeState, merge_state},
};
use crate::{ids::RepositoryId, work::projects::forge};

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
    let progress = match detail.pull.state {
        PullState::Open => Progress::Open {
            clean: merge_state(detail.mergeable_state) == MergeState::Clean,
        },
        PullState::Closed => Progress::Closed,
        PullState::Merged => Progress::Merged {
            into_default: target.default_branch.as_deref() == Some(&detail.pull.base_branch),
            commit: detail.pull.merge_sha.as_deref().and_then(commit),
            base: detail.pull.base_branch,
        },
    };
    Ok(Some(progress))
}

/// A commit ID of GitHub as 40 lower-case hex digits; `None` for anything else.
fn commit(sha: &str) -> Option<String> {
    let hex = sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit());
    hex.then(|| sha.to_ascii_lowercase())
}
