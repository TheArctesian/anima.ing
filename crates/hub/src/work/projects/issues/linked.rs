//! Whether an issue exists that a different domain links to: the piece of a workstream (WKS-004).

use async_graphql::{Context, ID, Result};
use provider_github::live::issues as github;
use source_exchange::Body;

use super::{graphql::ONE, views::is_pull_request};
use crate::{ids::RepositoryId, work::projects::forge};

/// Whether `repository` has the issue `number` now; a pull request is not an issue. One live read
/// of the request, counted against its budget.
///
/// # Errors
/// As the K1 root `issue`, with fixed words.
pub(crate) async fn exists(
    ctx: &Context<'_>,
    repository: RepositoryId,
    number: u64,
) -> Result<bool> {
    let target = forge::target(ctx, &ID(repository.to_string())).await?;
    let request = github::one_request(&target.name, number);
    let Some(reply) = forge::read(ctx, &target, request, ONE).await? else {
        return Ok(false);
    };
    forge::parsed(&reply, github::one_parse)?;
    Ok(!matches!(reply.response().body, Body::Read(body) if is_pull_request(body)))
}
