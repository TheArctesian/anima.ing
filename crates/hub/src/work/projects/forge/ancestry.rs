//! Whether a commit is an ancestor of the default branch, as GitHub says now (BLD-041, SF-009).

use async_graphql::{Context, Result};
use provider_github::live::compare;

use super::{Target, parsed, read};
use crate::engine::sources::Keep;

/// True only when GitHub says that `sha` is the default branch of `target` or an ancestor of
/// it. A commit of a fork that GitHub serves through the repository is not one. The answer is
/// never taken from the cache, fresh or stale. A repository with no known default branch has none.
///
/// # Errors
/// The K7 code and fixed words of a failed read.
pub async fn on_default_branch(ctx: &Context<'_>, target: &Target, sha: &str) -> Result<bool> {
    let Some(branch) = target.default_branch.as_deref() else {
        return Ok(false);
    };
    let request = compare::compare_request(&target.name, branch, sha);
    let Some(reply) = read(ctx, target, request, Keep::never()).await? else {
        return Ok(false);
    };
    Ok(parsed(&reply, compare::compare_parse)?.head_is_ancestor())
}
